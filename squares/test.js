import { center } from "./index.js";
import assert from "node:assert/strict";
assert.deepEqual(center("e4"), {x:56.25, y:56.25});
assert.deepEqual(center("a1","black"), {x:93.75, y:6.25});
const seen = new Set();
for (const f of "abcdefgh") for (let i=1;i<=8;i++) {
  const {x,y}=center(f+i);
  seen.add(x+","+y);
  assert.deepEqual(center(f+i,"black"),{x:100-x,y:100-y});
}
assert.equal(seen.size,64);
assert.throws(()=>center("a9"));
assert.throws(()=>center("a1","red"));
