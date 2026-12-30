// Writes js_reference.txt from the functions in the original lower-hem-kin.html.
// Usage: node tests/reference/make_reference.mjs
import { readFileSync, writeFileSync } from "node:fs";

const page = readFileSync(new URL("../../lower-hem-kin.html", import.meta.url), "utf8");
const script = page.split("<script>")[1].split("</script>")[0];
const between = (from, to) => script.slice(script.indexOf(from), script.indexOf(to));
const source = [
  between("const D2R", "/* ---------- stereonet ---------- */"),
  between("/* ---------- block diagram", "function renderBlock"),
].join("\n");

const stub = { value: "", textContent: "" };
const api = new Function("document", `${source}
  return { S, exampleData, parseData, buildScene, planarCrit, wedgeCrit, flexCrit,
           directInt, directBase, data: () => ({ planes, poles, inters }) };`)(
  { getElementById: () => stub });

const out = [];
const num = v => (Math.abs(v) < 5e-7 ? 0 : v).toFixed(6);
stub.value = api.exampleData();
for (const line of stub.value.split("\n")) out.push(`example ${line}`);
api.parseData();
const { poles, inters } = api.data();

const slopes = [[60, 180, 30, 20], [45, 90, 25, 30], [89, 0, 0, 45], [10, 359, 60, 5], [75, 235, 35, 15]];
for (const [sd, sdd, phi, ll] of slopes) {
  Object.assign(api.S, { sd, sdd, phi, ll });
  out.push(`slope ${sd} ${sdd} ${phi} ${ll}`);
  const bits = list => list.map(q => [+api.planarCrit(q.t, q.p), +api.wedgeCrit(q.t, q.p),
    +api.flexCrit(q.t, q.p), api.directInt(q.t, q.p), api.directBase(q.t, q.p)].join("")).join(" ");
  const grid = [];
  for (let t = 0.5; t < 360; t += 7) for (let p = 0.5; p < 90; p += 3) grid.push({ t, p });
  out.push(`poles ${bits(poles)}`, `inters ${bits(inters)}`, `grid ${bits(grid)}`);
  for (const mode of ["planar", "wedge", "flexural", "direct", "oblique"]) {
    api.S.mode = mode;
    const scene = api.buildScene();
    out.push(`scene ${mode}`);
    for (const o of scene.objs) out.push(`solid ${o.verts.flat().map(num).join(" ")}`);
    for (const [a, b] of scene.arrows) out.push(`arrow ${[...a, ...b].map(num).join(" ")}`);
    for (const [at, text] of scene.labels) out.push(`label ${at.map(num).join(" ")} ${text}`);
  }
}
writeFileSync(new URL("js_reference.txt", import.meta.url), out.join("\n") + "\n");
