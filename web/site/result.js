const FEW = 40;
const SLICES = 5;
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

function split([low, high]) {
  const parts = [["ai", low], ["unsure", high - low], ["human", 100 - high]];
  const bar = el("div", "split", ...parts.map(([name, share]) => {
    const part = el("i", name);
    part.style.width = `${share}%`;
    part.title = `${name} ${percent(share)}`;
    return part;
  }));
  const key = el("div", "key small", ...parts.map(([name, share]) => el("span", "", el("i", name), `${name} `, el("span", "dim", percent(share)))));
  return [bar, key];
}

function named(models) {
  const all = Object.entries(models).sort((a, b) => b[1] - a[1]).map(([name, lines]) => ({ name: author(name), lines, sure: name !== "unknown-ai" }));
  const [sure, unsure] = [all.filter((m) => m.sure), all.filter((m) => !m.sure)];
  const rest = sure.splice(SLICES);
  if (rest.length) unsure.push({ name: count(rest.length, "other"), lines: rest.reduce((n, m) => n + m.lines, 0) });
  return [...sure.map((m, i) => ({ ...m, color: `slice${i + 1}` })), ...unsure.map((m, i) => ({ ...m, color: `rest${i + 1}` }))];
}

function pie(models, total) {
  const make = (tag, set) => {
    const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [k, v] of Object.entries(set)) e.setAttribute(k, v);
    return e;
  };
  const svg = make("svg", { viewBox: "-50 -50 100 100", role: "img", "aria-label": "share of each model" });
  let angle = -Math.PI / 2;
  for (const { name, lines, color } of models) {
    const from = [50 * Math.cos(angle), 50 * Math.sin(angle)];
    angle += (2 * Math.PI * lines) / total;
    const to = [50 * Math.cos(angle), 50 * Math.sin(angle)];
    const slice = lines === total
      ? make("circle", { r: 50, class: color })
      : make("path", { d: `M0 0L${from}A50 50 0 ${lines * 2 > total ? 1 : 0} 1 ${to}Z`, class: color });
    const tip = make("title", {});
    tip.textContent = `${name}, ${percent((100 * lines) / total)}, ${count(lines, "line")}`;
    slice.append(tip);
    svg.append(slice);
  }
  return svg;
}

function models(report) {
  const found = named(report.models);
  if (!found.length) return [];
  const total = found.reduce((n, m) => n + m.lines, 0);
  const list = el("div", "list", ...found.flatMap(({ name, lines, color }) => [
    el("i", color), el("span", "", name), el("span", "right", percent((100 * lines) / total)), el("span", "right dim small", count(lines, "line")),
  ]));
  return [
    el("h2", "", "written by"),
    el("div", "models", pie(found, total), list),
    el("p", "dim small", `of the ${count(total, "line")} it is sure ai wrote.`),
  ];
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
  const facts = [count(report.files_scanned, "file"), count(report.code_lines, "line")];
  const notes = [];
  if (total > sources.size + lost) notes.push(`big repo: this is a sample of its ${number(total)} code files.`);
  if (truncated) notes.push("github did not list every file, the repo is too big.");
  if (lost) notes.push(`${count(lost, "file")} could not be downloaded.`);
  return [
    el("div", "dim", report.root),
    el("div", "total", el("b", "", percent(report.ai_percent)), el("span", "", verdict(report.ai_percent))),
    el("div", "dim small", facts.join(" · ")),
    ...notes.map((n) => el("div", "dim small", n)),
    ...split(report.ai_percent_range),
    ...models(report),
    el("h2", "", "files"),
    rows(report, sources),
    el("footer", "dim small", "a guess, not proof. it can be wrong about people."),
  ];
}
