// PsiDE aliases only the model's two timer imports to this module. Browser,
// React and host timers keep real time. Let every pending promise settle
// before and after each callback, then move to the next deadline.
let now = 0;
let sequence = 0;
const queue = new Map<number, { due: number; run: () => void }>();
export function setTimeout(run: () => void, delay: number) {
    const id = ++sequence;
    queue.set(id, { due: now + delay, run });
    return id;
}
export function clearTimeout(id?: number) {
    if (id !== undefined) queue.delete(id);
}

const nextTask = () => new Promise<void>((resolve) => {
    const channel = new MessageChannel();
    channel.port1.onmessage = () => {
        channel.port1.close();
        channel.port2.close();
        resolve();
    };
    channel.port2.postMessage(0);
});

export async function advance(milliseconds: number) {
    const until = now + milliseconds;
    await nextTask();
    for (let count = 0; count < 1000; count++) {
        const next = [...queue].sort((a, b) => a[1].due - b[1].due)[0];
        if (!next || next[1].due > until) {
            now = until;
            return;
        }
        const [id, task] = next;
        queue.delete(id);
        now = task.due;
        task.run();
        await nextTask();
    }
    throw new Error("Favor model timer did not settle");
}
