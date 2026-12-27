const FEW = 40;
const number = (n) => n.toLocaleString("en-US");
const percent = (x) => (x > 0 && x < 0.5 ? "<1%" : `${Math.round(x)}%`);
const count = (n, thing) => `${number(n)} ${thing}${n === 1 ? "" : "s"}`;

function el(tag, className, ...inside) {
  const e = document.createElement(tag);
  e.className = className;
  e.append(...inside);
  return e;
}

function verdict(ai) {
  if (ai >= 60) return "looks ai-written";
  return ai >= 25 ? "part ai, part human" : "looks human-written";
}

function author(name) {
  if (name === "unknown-ai") return "some ai, not sure which";
  const [family, model] = name.split("/");
  if (model === "?") return `${family}, not sure which`;
  return model.startsWith("gpt-") ? model : model.replaceAll("-", " ");
}

function models(report) {
  const box = el("div", "models");
  for (const [name, lines] of Object.entries(report.models).sort((a, b) => b[1] - a[1])) {
    box.append(el("span", "", author(name)), el("span", "right", percent((100 * lines) / report.code_lines)));
  }
  return box;
}

function code(file, source) {
  const lines = new TextDecoder().decode(source).split(/\r\n|\r|\n/);
  return el("div", "code", ...file.lines.map(({ verdict, author: by, ai_probability }, i) => {
    const line = el("div", verdict, lines[i]);
    if (verdict !== "blank") line.title = `${percent(100 * ai_probability)} ai${by ? `, ${author(by)}` : ""}`;
    return line;
  }));
}

function row(file, source) {
  const bar = el("span", "bar", el("i", ""));
  bar.firstChild.style.width = `${file.ai_percent}%`;
  const path = el("span", "path", el("bdi", "", file.path));
  path.title = file.path;
  const box = el("details", "", el("summary", "", path, bar, el("span", "right", percent(file.ai_percent))));
  box.addEventListener("toggle", () => box.append(code(file, source)), { once: true });
  return box;
}

function rows(report, sources) {
  const box = el("div", "");
  const add = (files) => box.append(...files.map((f) => row(f, sources.get(f.path))));
  add(report.files.slice(0, FEW));
  if (report.files.length > FEW) {
    const more = el("button", "more small", `show all ${number(report.files.length)} files`);
    more.onclick = () => {
      more.remove();
      add(report.files.slice(FEW));
    };
    box.append(more);
  }
  return box;
}

export function show({ report, sources, total, truncated, lost }) {
  const [low, high] = report.ai_percent_range;
  const facts = [count(report.files_scanned, "file"), count(report.code_lines, "line"), `${percent(high - low)} of lines unsure`];
  const notes = [];
  if (total > sources.size + lost) notes.push(`big repo: this is a sample of its ${number(total)} code files.`);
  if (truncated) notes.push("github did not list every file, the repo is too big.");
  if (lost) notes.push(`${count(lost, "file")} could not be downloaded.`);
  return [
    el("div", "dim", report.root),
    el("div", "total", el("b", "", percent(report.ai_percent)), el("span", "", verdict(report.ai_percent))),
    el("div", "dim small", facts.join(" · ")),
    ...notes.map((n) => el("div", "dim small", n)),
    models(report),
    rows(report, sources),
    el("footer", "dim small", "a guess, not proof. it can be wrong about people."),
  ];
}
