// The bundled browser encoder API used by the request sheet.
declare const QRCode: {
    toDataURL(value: string, options: {
        margin: number;
        width: number;
        errorCorrectionLevel: "L" | "M" | "Q" | "H";
    }): Promise<string>;
};
export default QRCode;
