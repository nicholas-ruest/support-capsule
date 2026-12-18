import init, { sanitize, verify_capsule_json } from "../pkg/support_capsule_wasm.js";
import { shortReceipt, safePercent } from "./presentation";
import "./style.css";

type Entity = { id: string; kind: string; pseudonym: string; events: number[] };
type BraidNode = { entity: string; event: number; lane: number };
type Capsule = {
  schema_version: string;
  sanitized_text: string;
  entities: Entity[];
  braid: BraidNode[];
  receipt: string;
  manifest: string;
  transfer_frames: string[];
  source_format: string;
  quality: { detected: number; replaced: number; retained_fields: number; structure_retention_ratio: number; abstained: boolean };
  warnings: string[];
  export_eligibility: "ready" | "review_required" | "blocked";
};

const sample = `ts=2026-12-17T14:03:12Z level=error service=checkout user=alex.morgan@example.com ip=192.0.2.44 message="payment retry timed out"
ts=2026-12-17T14:03:14Z level=warn service=checkout user=alex.morgan@example.com phone=416-555-0199 message="fallback selected"
ts=2026-12-17T14:03:16Z level=info service=gateway token=SC12345678abcdefgh message="provider accepted retry"
ts=2026-12-17T14:03:18Z level=info service=checkout user=alex.morgan@example.com ip=192.0.2.44 message="order recovered"`;

document.querySelector<HTMLDivElement>("#app")!.innerHTML = `
  <header class="mast">
    <div class="brand"><span class="mark" aria-hidden="true">◒</span><span>Support Capsule</span></div>
    <div class="local">LOCAL-ONLY · RUST/WASM</div>
  </header>
  <section class="hero">
    <div>
      <p class="eyebrow">Share the failure. Keep the people private.</p>
      <h1>Logs that still tell the <em>whole story.</em></h1>
      <p class="lede">Turn raw support evidence into a pseudonymized capsule. Repeated identities stay connected, event order stays intact, and the receipt changes if anything does.</p>
    </div>
    <div class="hero-orbit" aria-hidden="true"><i></i><i></i><i></i><b>RAW</b><b>SAFE</b></div>
  </section>
  <section id="workbench" class="workbench" aria-label="Support capsule workbench">
    <div class="steps" aria-label="Workflow">
      <span class="active">01 Import</span><span>02 Inspect braid</span><span>03 Export capsule</span>
    </div>
    <div class="grid">
      <section class="panel input-panel">
        <div class="panel-head"><div><small>INPUT</small><h2>Raw incident log</h2></div><button id="sample">Load sample</button></div>
        <label for="source">JSONL, logfmt, or plain text · 256 KiB max</label>
        <textarea id="source" spellcheck="false" aria-describedby="privacy-note"></textarea>
        <div class="actions">
          <button id="sanitize" class="primary">Build safe capsule <span>→</span></button>
          <button id="clear">Clear</button>
        </div>
        <p id="privacy-note" class="privacy">Nothing leaves this tab. Raw identities are never written to browser storage.</p>
        <div id="error" class="error" role="alert" hidden></div>
      </section>
      <section class="panel result-panel" aria-live="polite">
        <div id="empty" class="empty">
          <div class="empty-icon">⌁</div>
          <h2>Your event braid appears here</h2>
          <p>Load the sample or paste a bounded incident log.</p>
        </div>
        <div id="result" hidden>
          <div class="panel-head"><div><small>INSPECTION</small><h2>Identity-preserving braid</h2></div><span id="format" class="pill"></span></div>
          <div id="metrics" class="metrics"></div>
          <svg id="braid" class="braid" viewBox="0 0 720 280" role="img" aria-labelledby="braid-title braid-desc">
            <title id="braid-title">Sanitized entity and event braid</title>
            <desc id="braid-desc">Lines connect repeated pseudonymous entities across events in arrival order.</desc>
          </svg>
          <div id="legend" class="legend"></div>
          <details><summary>Sanitized output</summary><pre id="output"></pre></details>
          <div class="receipt-row"><div><small>QUDAG RECEIPT</small><code id="receipt"></code></div><button id="download">Download capsule</button></div>
          <p id="warning" class="warning"></p>
        </div>
      </section>
    </div>
  </section>
  <footer><span>MIT · 2026 Nicholas Ruest</span><span>Not an anonymity or universal PII-detection guarantee.</span></footer>
`;

const source = document.querySelector<HTMLTextAreaElement>("#source")!;
const result = document.querySelector<HTMLDivElement>("#result")!;
const empty = document.querySelector<HTMLDivElement>("#empty")!;
const errorBox = document.querySelector<HTMLDivElement>("#error")!;
let current: Capsule | null = null;
let currentJson = "";

function freshSalt(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function escapeText(value: string): string {
  const node = document.createElement("span");
  node.textContent = value;
  return node.innerHTML;
}

function renderBraid(capsule: Capsule): void {
  const svg = document.querySelector<SVGSVGElement>("#braid")!;
  svg.querySelectorAll("g").forEach((node) => node.remove());
  const ns = "http://www.w3.org/2000/svg";
  const group = document.createElementNS(ns, "g");
  const eventCount = Math.max(1, ...capsule.braid.map((node) => node.event + 1));
  capsule.entities.forEach((entity, lane) => {
    const points = entity.events.map((event) => {
      const x = 90 + (event / Math.max(1, eventCount - 1)) * 540;
      const y = 60 + lane * Math.min(48, 170 / Math.max(1, capsule.entities.length - 1));
      return `${x},${y}`;
    }).join(" ");
    const line = document.createElementNS(ns, "polyline");
    line.setAttribute("points", points);
    line.setAttribute("class", `strand strand-${lane % 4}`);
    group.appendChild(line);
    entity.events.forEach((event) => {
      const circle = document.createElementNS(ns, "circle");
      circle.setAttribute("cx", String(90 + (event / Math.max(1, eventCount - 1)) * 540));
      circle.setAttribute("cy", String(60 + lane * Math.min(48, 170 / Math.max(1, capsule.entities.length - 1))));
      circle.setAttribute("r", "7");
      circle.setAttribute("class", `node node-${lane % 4}`);
      group.appendChild(circle);
    });
  });
  svg.appendChild(group);
}

function render(capsule: Capsule): void {
  current = capsule;
  empty.hidden = true;
  result.hidden = false;
  document.querySelector("#format")!.textContent = capsule.source_format.toUpperCase();
  document.querySelector("#metrics")!.innerHTML = `
    <div><b>${capsule.quality.replaced}</b><span>spans replaced</span></div>
    <div><b>${capsule.entities.length}</b><span>linked identities</span></div>
    <div><b>${safePercent(capsule.quality.structure_retention_ratio)}</b><span>structure retained</span></div>`;
  document.querySelector("#legend")!.innerHTML = capsule.entities.map((entity, lane) =>
    `<span><i class="node-${lane % 4}"></i>${escapeText(entity.pseudonym)}</span>`
  ).join("");
  document.querySelector("#output")!.textContent = capsule.sanitized_text;
  document.querySelector("#receipt")!.textContent = shortReceipt(capsule.receipt);
  document.querySelector("#warning")!.textContent = capsule.warnings.join(" ");
  const download = document.querySelector<HTMLButtonElement>("#download")!;
  download.disabled = capsule.export_eligibility !== "ready";
  download.textContent = capsule.export_eligibility === "ready" ? "Download capsule" : "Review required";
  renderBraid(capsule);
  localStorage.setItem("support-capsule:last-safe", JSON.stringify(capsule));
}

async function build(): Promise<void> {
  errorBox.hidden = true;
  try {
    const candidateJson = sanitize(source.value, freshSalt());
    if (!verify_capsule_json(candidateJson)) throw new Error("Rust rejected capsule integrity");
    currentJson = candidateJson;
    render(JSON.parse(candidateJson) as Capsule);
  } catch (error) {
    errorBox.textContent = String(error);
    errorBox.hidden = false;
  }
}

document.querySelector("#sample")!.addEventListener("click", () => { source.value = sample; void build(); });
document.querySelector("#sanitize")!.addEventListener("click", () => { void build(); });
document.querySelector("#clear")!.addEventListener("click", () => { source.value = ""; errorBox.hidden = true; source.focus(); });
document.querySelector("#download")!.addEventListener("click", () => {
  if (!current || current.export_eligibility !== "ready") return;
  const blob = new Blob([currentJson || JSON.stringify(current, null, 2)], { type: "application/json" });
  const anchor = document.createElement("a");
  anchor.href = URL.createObjectURL(blob);
  anchor.download = `support-capsule-${shortReceipt(current.receipt)}.json`;
  anchor.click();
  URL.revokeObjectURL(anchor.href);
});

await init();
const restored = localStorage.getItem("support-capsule:last-safe");
if (restored) {
  try {
    if (!verify_capsule_json(restored)) throw new Error("invalid stored capsule");
    currentJson = restored;
    render(JSON.parse(restored) as Capsule);
  } catch { localStorage.removeItem("support-capsule:last-safe"); }
}
source.value = sample;
