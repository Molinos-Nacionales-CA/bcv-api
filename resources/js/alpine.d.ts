declare module 'alpinejs' {
    interface Alpine {
        start(): void;
        data(name: string, callback: (...args: unknown[]) => unknown): void;
        store(name: string, value?: unknown): unknown;
        plugin(callback: (alpine: Alpine) => void): void;
        [key: string]: unknown;
    }

    const Alpine: Alpine;

    export default Alpine;
}
