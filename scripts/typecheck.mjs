// Use the same strict, in-memory compiler and declarations as PsiDE.
// Optional second argument verifies annotation coverage using actual build output.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const sdk = process.argv[2] || process.env.PSIDE_SDK;
if (!sdk) throw Error("Supply the directory containing PsiDE's typecheck.mjs as argument one or set PSIDE_SDK.");
const load = name => import(pathToFileURL(resolve(sdk, name)).href);
const { readTree } = await load("host.mjs");
const { projectPlan } = await load("app-plan.mjs");
const { checkTypes } = await load("typecheck.mjs");
const files = await readTree(root);
const { manifest: app } = projectPlan(files);
for (const entry of [app.entry, "ui/src/welcome.ts", ...Object.values(app.web?.workers ?? {})]) {
    if (!files.has(entry) || !/\.tsx?$/.test(entry)) throw Error("Missing TypeScript entry " + entry);
}
const result = await checkTypes(files);
console.log(result.message);
if (!result.ok || !result.checked) process.exitCode = 1;

if (process.argv[3]) {
    const { generateDocs, readDocs } = await load("schema-docs.mjs");
    const { extractSchemas } = await load("schema.mjs");
    for (const [account, stem, path] of [
        ["favor", "favor", "docs/favor.rs"],
        ["favor+1", "favor-query", "docs/favor-rpc.rs"],
    ]) {
        // The docs hash covers the exact service record embedded in the Wasm.
        // The accompanying schema file contains its schema field alone.
        const prefix = join(process.argv[3], stem);
        const bytes = extractSchemas(await readFile(prefix + ".wasm")).get("service.schema.json");
        assert(bytes, "Missing embedded schema for " + account);
        const { schema } = JSON.parse(new TextDecoder().decode(bytes));
        assert.equal(schema.service, account);
        assert.deepEqual(JSON.parse(await readFile(prefix + ".schema.json")), schema);
        const docs = await generateDocs(bytes, [{ path, language: "rust", data: files.get(path) }]);
        const verified = await readDocs(docs, bytes);
        for (const action of Object.keys(schema.actions)) {
            if (!verified.actions[action]?.description) throw Error("Undocumented action " + action);
        }
        const types = new Map(schema.types.types.map(type => [type.name, type.type.value]));
        for (let [name, type] of types) {
            if (name.startsWith("@")) continue;
            const row = verified.types[name];
            if (!row?.description) throw Error("Undocumented type " + name);
            const seen = new Set();
            while (type.Type) {
                if (seen.has(type)) throw Error("Circular type alias " + name);
                seen.add(type);
                type = types.get(type.Type.type);
            }
            for (const member of type.Object?.members ?? []) {
                if (!row.params.some(p => p.name === member.name && p.description))
                    throw Error("Undocumented field " + name + "." + member.name);
            }
        }
        console.log(verified.service, Object.keys(verified.actions).length + " actions",
                    Object.keys(verified.types).length + " named types", verified.schemaSha256);
    }
}
