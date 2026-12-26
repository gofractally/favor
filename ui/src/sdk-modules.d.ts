// PsiDE's strict, in-memory checker loads .ts and .tsx files only.
// Describe just the JavaScript modules used by the two pages and their tests.
declare module "*goodwill.mjs" {
    type Methods = import("./plugin").FavorMethods;
    type Tie = import("./plugin").Tie;
    type Call = <K extends "units" | "tie">(method: K, args: Methods[K]["args"]) => Promise<Methods[K]["result"]>;
    type Figures = { shown: bigint | null; offer: bigint; back: bigint; already: bigint | null };
    export const UNIT: 1002;
    export const DEFAULT_OFFER: 200n;
    export function steps(value: unknown): bigint;
    export function written(amount: bigint, places: number): string;
    export function figures(shown: unknown, extended: unknown, places: number): Figures;
    export function read(call: Call, inviter: string): Promise<Figures & { unit: import("./plugin").Unit; tie: Tie | null }>;
    export function extending(inviter: string, offer: bigint, tie: Pick<Tie, "your_fee_ppm" | "your_forwarding"> | null): Methods["extend"]["args"];
}
declare module "*money.mjs" {
    type Unit = import("./plugin").Unit;
    export const MAX: 9000000000000000n;
    export function unitTyped(units: readonly Unit[], text: string): Unit;
    export function typed(text: string, unit: Pick<Unit, "letters" | "places">): bigint;
    export function decimal(amount: bigint, places: number): string;
    export function ppm(value: string): number;
    export function percent(value: number): string;
}
declare module "*qrcode.mjs" {
    const QRCode: {
        toDataURL(value: string, options: {
            margin: number;
            width: number;
            errorCorrectionLevel: "L" | "M" | "Q" | "H";
        }): Promise<string>;
    };
    export default QRCode;
}
