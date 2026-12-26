import { file, assert, test } from "./web-spec.mjs";
import { advance } from "./clock";
import { Model } from "../ui/src/model";
import { FakePlugin, settle } from "../ui/src/test/fake-plugin";
import { requestLink, readRequestLink } from "../ui/src/links";
import QRCode from "../ui/vendor/qrcode.mjs";

file("Browser integration");
test("coalesces bursts and cancels the queued refresh when leaving", async () => {
    const plugin = new FakePlugin();
    const model = new Model(plugin);
    const stop = model.start();
    await settle();
    const before = plugin.count("people");
    plugin.emitChanged();
    await advance(49);
    assert.equal(plugin.count("people"), before);
    plugin.emitChanged();
    await advance(49);
    assert.equal(plugin.count("people"), before);
    await advance(1);
    assert.equal(plugin.count("people"), before + 1);
    plugin.emitChanged();
    stop();
    await advance(80);
    assert.equal(plugin.count("people"), before + 1);
});

test("renders the requested amount as a local QR image with the secret confined to the fragment", async () => {
    const request = { from: "alice", unit: 1002, amount: 50000n, secret: "ab".repeat(32) };
    const url = new URL(requestLink("https://favor.test", request));
    assert.equal(url.pathname + url.search, "/");
    assert.deepEqual(readRequestLink(url.hash), request);
    const png = await QRCode.toDataURL(url.href, { margin: 1, width: 220, errorCorrectionLevel: "M" });
    assert.match(png, /^data:image\/png;base64,iVBOR/);
    const bytes = Uint8Array.from(atob(png.split(",")[1]), c => c.charCodeAt(0));
    const header = new DataView(bytes.buffer);
    assert.equal(header.getUint32(16), 220);
    assert.equal(header.getUint32(20), 220);
});
