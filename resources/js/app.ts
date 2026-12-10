import Alpine from 'alpinejs';

type CopyState = 'idle' | 'copied' | 'error';

const RESET_DELAY = 2000;

/**
 * Copia texto al portapapeles sin depender de la Clipboard API.
 * Se usa como respaldo en contextos no seguros o cuando el navegador
 * rechaza `navigator.clipboard.writeText`.
 */
function legacyCopy(text: string): boolean {
    const textarea = document.createElement('textarea');
    textarea.value = text;
    textarea.setAttribute('readonly', '');
    textarea.style.position = 'fixed';
    textarea.style.top = '0';
    textarea.style.left = '0';
    textarea.style.width = '1px';
    textarea.style.height = '1px';
    textarea.style.padding = '0';
    textarea.style.border = 'none';
    textarea.style.outline = 'none';
    textarea.style.boxShadow = 'none';
    textarea.style.background = 'transparent';
    textarea.style.opacity = '0';

    const previousFocus = document.activeElement;

    document.body.appendChild(textarea);
    textarea.focus();
    textarea.select();
    textarea.setSelectionRange(0, text.length);

    let copied = false;

    try {
        copied = document.execCommand('copy');
    } catch {
        copied = false;
    }

    textarea.remove();

    if (previousFocus instanceof HTMLElement) {
        previousFocus.focus();
    }

    return copied;
}

async function writeClipboard(text: string): Promise<void> {
    if (window.isSecureContext && navigator.clipboard?.writeText) {
        try {
            await navigator.clipboard.writeText(text);
            return;
        } catch {
            // Permiso denegado, documento sin foco, etc. Probamos el método heredado.
        }
    }

    if (!legacyCopy(text)) {
        throw new Error('No se pudo copiar al portapapeles.');
    }
}

interface CopyTextComponent {
    state: CopyState;
    timer: number;
    copy(source: Element | string | null): Promise<void>;
    select(source: unknown): void;
    finish(state: CopyState): void;
}

function createCopyText(): CopyTextComponent {
    return {
        state: 'idle',
        timer: 0,

        async copy(source) {
            const text = (typeof source === 'string' ? source : (source?.textContent ?? '')).trim();

            if (text === '') {
                this.finish('error');
                return;
            }

            try {
                await writeClipboard(text);
                this.finish('copied');
            } catch {
                // Deja el texto seleccionado para que se pueda copiar a mano.
                this.select(source);
                this.finish('error');
            }
        },

        select(source) {
            if (!(source instanceof HTMLElement)) {
                return;
            }

            const range = document.createRange();
            range.selectNodeContents(source);

            const selection = document.getSelection();

            if (!selection) {
                return;
            }

            selection.removeAllRanges();
            selection.addRange(range);
        },

        finish(state) {
            window.clearTimeout(this.timer);
            this.state = state;
            this.timer = window.setTimeout(() => {
                this.state = 'idle';
            }, RESET_DELAY);
        },
    };
}

Alpine.data('copyText', () => createCopyText());

type ConfirmTone = 'danger' | 'primary';

interface ConfirmStore {
    open: boolean;
    title: string;
    message: string;
    confirmLabel: string;
    cancelLabel: string;
    tone: ConfirmTone;
    ask(form: HTMLFormElement): void;
    accept(): void;
    cancel(): void;
    trapTab(event: KeyboardEvent, root: HTMLElement): void;
}

function createConfirmStore(): ConfirmStore {
    let pending: HTMLFormElement | null = null;
    let previousFocus: HTMLElement | null = null;

    const release = () => {
        document.documentElement.style.overflow = '';
        previousFocus?.focus();
        previousFocus = null;
    };

    return {
        open: false,
        title: '',
        message: '',
        confirmLabel: 'Confirmar',
        cancelLabel: 'Cancelar',
        tone: 'danger',

        ask(form) {
            const data = form.dataset;

            pending = form;
            previousFocus =
                document.activeElement instanceof HTMLElement ? document.activeElement : null;

            this.title = data.confirmTitle ?? '¿Confirmar acción?';
            this.message = data.confirmMessage ?? '';
            this.confirmLabel = data.confirmLabel ?? 'Confirmar';
            this.cancelLabel = data.confirmCancel ?? 'Cancelar';
            this.tone = data.confirmTone === 'primary' ? 'primary' : 'danger';
            this.open = true;

            document.documentElement.style.overflow = 'hidden';
        },

        accept() {
            const form = pending;

            pending = null;
            this.open = false;
            release();

            form?.submit();
        },

        cancel() {
            if (!this.open) {
                return;
            }

            pending = null;
            this.open = false;
            release();
        },

        trapTab(event, root) {
            if (!this.open) {
                return;
            }

            const focusable = Array.from(
                root.querySelectorAll<HTMLElement>(
                    'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
                ),
            ).filter((element) => element.offsetParent !== null);

            if (focusable.length === 0) {
                return;
            }

            const first = focusable[0];
            const last = focusable[focusable.length - 1];

            if (!event.shiftKey && document.activeElement === last) {
                event.preventDefault();
                first.focus();
            } else if (event.shiftKey && document.activeElement === first) {
                event.preventDefault();
                last.focus();
            }
        },
    };
}

Alpine.store('confirm', createConfirmStore());

(window as unknown as { Alpine: typeof Alpine }).Alpine = Alpine;

Alpine.start();
