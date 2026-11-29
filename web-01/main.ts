import init, { ReadSession } from "./pkg/momentum_web.js";

interface SerialPort {
  getInfo(): { bluetoothServiceClassId?: string | number };
  open(options: { baudRate: number }): Promise<void>;
  readonly readable: ReadableStream<Uint8Array> | null;
  readonly writable: WritableStream<Uint8Array> | null;
  close(): Promise<void>;
}

interface Serial {
  requestPort(options: {
    filters: { bluetoothServiceClassId: string }[];
    allowedBluetoothServiceClassIds: string[];
  }): Promise<SerialPort>;
}

const service = "a2129ff3-081b-4c45-8afe-469d9c4842ec";
const serial = (navigator as Navigator & { serial?: Serial }).serial;
const connect = document.querySelector<HTMLButtonElement>("#connect")!;
const stop = document.querySelector<HTMLButtonElement>("#stop")!;
const status = document.querySelector("#status")!;
const model = document.querySelector("#model")!;
const firmware = document.querySelector("#firmware")!;
const battery = document.querySelector("#battery")!;
let active: AbortController | undefined;

function show(reads: ReadSession) {
  const percent = reads.battery();
  model.textContent = reads.model_confirmed() ? "MOMENTUM 5" : "—";
  firmware.textContent = reads.firmware() ?? "—";
  battery.textContent = percent === undefined ? "—" : `${percent} %`;
}

function withAbort<T>(operation: Promise<T>, signal: AbortSignal): Promise<T> {
  return new Promise((resolve, reject) => {
    function abort() { reject(signal.reason); }
    signal.addEventListener("abort", abort, { once: true });
    if (signal.aborted) abort();
    operation.then(resolve, reject).finally(() => signal.removeEventListener("abort", abort));
  });
}

function message(error: unknown): string {
  if (typeof error === "string") return error; // Messages fixes du module Rust.
  if (error instanceof DOMException) {
    switch (error.name) {
      case "NotFoundError": return "Sélection annulée ou casque indisponible.";
      case "NotAllowedError":
      case "SecurityError": return "Permission série refusée.";
      case "TimeoutError": return "Délai dépassé pendant la lecture.";
      case "AbortError": return "Lecture interrompue.";
      case "NetworkError": return "Port inaccessible, occupé ou déconnecté.";
    }
  }
  return "Le port série a renvoyé une erreur.";
}

async function readPort(port: SerialPort, signal: AbortSignal) {
  signal.throwIfAborted();
  status.textContent = "Ouverture du service GAIA…";
  await port.open({ baudRate: 115200 });
  let reads: ReadSession | undefined;
  let reader: ReadableStreamDefaultReader<Uint8Array> | undefined;
  let writer: WritableStreamDefaultWriter<Uint8Array> | undefined;
  let complete = false;
  try {
    signal.throwIfAborted();
    reads = new ReadSession();
    reader = port.readable?.getReader();
    writer = port.writable?.getWriter();
    if (!reader || !writer) throw new Error("Flux série indisponibles.");
    while (true) {
      signal.throwIfAborted();
      const request = reads.request();
      if (!request) break;
      const deadline = AbortSignal.any([signal, AbortSignal.timeout(5000)]);
      status.textContent = "Lecture GAIA en cours…";
      await withAbort(writer.write(request), deadline);
      for (;;) {
        const { value, done } = await withAbort(reader.read(), deadline);
        if (done) throw new DOMException("Fin du flux.", "NetworkError");
        if (reads.receive(value)) break;
      }
      show(reads);
    }
    complete = true;
  } finally {
    if (reads) {
      show(reads);
      reads.free();
    }
    // Arrêter les flux, libérer les verrous, puis fermer le port.
    await Promise.allSettled([reader?.cancel(), complete ? undefined : writer?.abort()]);
    reader?.releaseLock();
    writer?.releaseLock();
    await port.close();
  }
  status.textContent = "Lectures terminées. Port fermé.";
}

connect.addEventListener("click", async () => {
  if (!serial || active) return;
  const controller = new AbortController();
  active = controller;
  connect.disabled = true;
  model.textContent = firmware.textContent = battery.textContent = "—";
  status.textContent = "Sélectionnez le casque déjà appairé.";
  try {
    // Le sélecteur doit être invoqué directement pendant le geste utilisateur.
    const port = await serial.requestPort({
      filters: [{ bluetoothServiceClassId: service }],
      allowedBluetoothServiceClassIds: [service],
    });
    const selected = port.getInfo().bluetoothServiceClassId;
    if (typeof selected !== "string" || selected.toLowerCase() !== service) {
      status.textContent = "Le service GAIA attendu n’est pas confirmé.";
      return;
    }
    await navigator.locks.request("openheadset-web-01", { ifAvailable: true }, async lock => {
      if (!lock) {
        status.textContent = "Un autre onglet de ce prototype utilise déjà le port.";
        return;
      }
      stop.disabled = false;
      await readPort(port, controller.signal);
    });
  } catch (error) {
    status.textContent = message(error);
  } finally {
    active = undefined;
    stop.disabled = true;
    connect.disabled = false;
  }
});

stop.addEventListener("click", () => active?.abort());
window.addEventListener("pagehide", () => active?.abort());

if (!window.isSecureContext || !serial || !navigator.locks) {
  status.textContent = "Web Serial ou le verrou inter-onglets est indisponible dans ce navigateur.";
} else {
  init().then(() => {
    status.textContent = "Web Serial disponible. Sélectionnez votre casque pour essayer les lectures.";
    connect.disabled = false;
  }).catch(() => {
    status.textContent = "Impossible de charger le module Rust/WASM local.";
  });
}
