// PsiDE resolves these against the current checkout in browser tests.
declare module "*?raw" {
    const source: string;
    export default source;
}
