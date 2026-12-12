import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const source = fs.readFileSync(new URL("../app/ui/app.js", import.meta.url), "utf8");
const block = source.split("// -------------------------------------------------------- workload modes ----")[1]
  .split("// ============================================================== boot ====")[0];

function fixture({ demo = true, plan } = {}) {
  function element(tag = "") {
    return { tag, hidden: false, isConnected: true, textContent: "", children: [], attrs: {}, handlers: {},
      setAttribute(name, val) { this.attrs[name] = val; },
      addEventListener(name, cb) { this.handlers[name] = cb; },
      append(child) { this.children.push(child); },
      replaceChildren() { this.children = []; } };
  }
  const panel = element("section");
  const nodes = Object.fromEntries(["title", "status", "policy", "file", "label", "plan"].map((key) => ["#workload-" + key, element()]));
  nodes["#workload-title"].parentNode = panel;
  const buttons = Object.fromEntries(["programming", "designer", "hybrid"].map((mode) => [mode, Object.assign(element("button"), { dataset: {workloadMode: mode} })]));
  const page = element("main"), views = {};
  const harness = vm.createContext({ DEMO: demo, localInvoke: plan || (() => assert.fail("demo must not invoke the host")), VIEWS: views, document: {createElement: element},
    $: (sel) => sel === "#page" ? page : nodes[sel],
    $$: () => Object.values(buttons),
    fetch() { assert.fail("preview must not call network"); },
    invoke() { assert.fail("preview must not call host"); } });
  vm.runInContext(block, harness);
  views.workload();
  return {nodes, buttons, page, panel};
}

const reply = (mode, overrides) => ({
  schema: 1, mode, status: "ready", execution_enabled: false, blockers: [],
  source: "synthetic", inventory_id: "a".repeat(64), plan_id: "b".repeat(64),
  observed_at: 1, expires_at: 31,
  operations: [{unit: "strata.service", action: "stop"}],
  rollback: [{unit: "strata.service", action: "start"}],
  ...overrides,
});
const load = (input, value) => {
  const raw = JSON.stringify(value);
  input.files = [{size: raw.length, text: async () => raw}];
  return input.handlers.change();
};

test("native mode buttons are keyboard and touch reachable, and selection never invokes the host", () => {
  const {nodes, buttons, page} = fixture();
  assert.equal((page.innerHTML.match(/<button type="button"/g) || []).length, 3);
  assert.equal((page.innerHTML.match(/min-height:44px/g) || []).length, 3);
  const modeNames = {programming: "Programming", designer: "Designer", hybrid: "Hybrid"};
  for (const [key, btn] of Object.entries(buttons)) {
    btn.handlers.click(); // Native button click, shared by keyboard and pointer input.
    assert.equal(btn.attrs["aria-pressed"], "true");
    assert.equal(Object.values(buttons).filter((b) => b.attrs["aria-pressed"] === "true").length, 1);
    assert.match(nodes["#workload-status"].textContent, new RegExp(modeNames[key] + " preview selected"));
    assert.equal(nodes["#workload-file"].disabled, false);
  }
});

test("offline rollback and downtime are explicit; file never claims live state", async () => {
  const {nodes, buttons} = fixture();
  buttons.hybrid.handlers.click();
  await load(nodes["#workload-file"], reply("hybrid"));
  const out = nodes["#workload-plan"];
  assert.equal(out.hidden, false);
  assert.match(nodes["#workload-status"].textContent, /not a live status/);
  assert.match(out.children[0].textContent, /expired/);
  assert.match(out.children.map((child) => child.textContent).join(" "), /Rollback steps.*interrupt a service/);
  assert.equal(out.children.filter((child) => child.tag === "ol")[0].children[0].textContent, "stop strata.service");
});

test("bad mode, executable reply, unsafe unit and oversized file are rejected", async () => {
  const {nodes, buttons} = fixture();
  buttons.designer.handlers.click();
  const input = nodes["#workload-file"];
  for (const value of [reply("hybrid"), reply("designer", {execution_enabled: true}),
      reply("designer", {operations: [{unit: "ssh.service", action: "start"}]})]) {
    await load(input, value);
    assert.match(nodes["#workload-status"].textContent, /not a valid preview/);
    assert.equal(nodes["#workload-plan"].hidden, true);
  }
  input.files = [{size: 65537, text() { assert.fail("oversize input read"); }}];
  await input.handlers.change();
  assert.match(nodes["#workload-status"].textContent, /64 KiB/);
});

test("a slow file cannot overwrite a later selection; blocker text remains text", async () => {
  const {nodes, buttons} = fixture();
  buttons.programming.handlers.click();
  const input = nodes["#workload-file"];
  let finish;
  input.files = [{size: 1, text: () => new Promise((resolve) => { finish = resolve; })}];
  const pending = input.handlers.change();
  buttons.hybrid.handlers.click();
  finish(JSON.stringify(reply("programming")));
  await pending;
  assert.match(nodes["#workload-status"].textContent, /Hybrid preview selected/);
  const injection = "<script>untrusted</script>";
  await load(input, reply("hybrid", {status: "blocked", source: undefined, observed_at: undefined, expires_at: undefined, blockers: [{detail: injection}], operations: [], rollback: []}));
  const out = nodes["#workload-plan"];
  assert.equal(out.children[1].textContent, injection);
  assert.equal(out.children[1].innerHTML, undefined);
});

test("host bridge sends only the approved mode and ignores a stale authenticated result", async () => {
  let finish;
  const seen = [];
  const blocked = (mode) => ({schema:1, mode, status:"blocked", source:"unavailable", execution_enabled:false,
    blockers:[{code:"telemetry_unavailable", detail:"Trusted telemetry is unavailable."}], operations:[], rollback:[]});
  const {nodes, buttons} = fixture({demo:false, plan(cmd, args) {
    seen.push([cmd, JSON.stringify(args)]);
    if (args.mode === "programming") return new Promise((resolve) => {finish=resolve;});
    return Promise.resolve(blocked(args.mode));
  }});
  const pending = buttons.programming.handlers.click();
  assert.match(nodes["#workload-status"].textContent, /Checking the Programming preview/);
  await buttons.hybrid.handlers.click();
  finish(blocked("programming"));
  await pending;
  assert.deepEqual(seen, [["ai_mode_plan",'{"mode":"programming"}'], ["ai_mode_plan",'{"mode":"hybrid"}']]);
  assert.equal(buttons.hybrid.attrs["aria-pressed"], "true");
  assert.match(nodes["#workload-status"].textContent, /No services were changed/);
  assert.equal(nodes["#workload-plan"].children[1].textContent, "Trusted telemetry is unavailable.");
});

test("host error does not surface arbitrary response text and leaves offline fallback usable", async () => {
  const {nodes, buttons} = fixture({demo:false, plan:()=>Promise.reject("untrusted response")});
  await buttons.designer.handlers.click();
  assert.match(nodes["#workload-status"].textContent,/could not load this preview/);
  assert.equal(nodes["#workload-plan"].hidden,true);
  assert.equal(nodes["#workload-file"].disabled,false);
});
