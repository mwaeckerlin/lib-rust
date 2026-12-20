/** Resolves a WebSocket endpoint using the current page's URL and protocol. */
export function webSocketUrl(path: string, page: Pick<Location, 'href' | 'protocol'> = location) {
  const url = new URL(path, page.href);
  url.protocol = page.protocol === 'https:' ? 'wss:' : 'ws:';
  return url;
}

type SocketOptions = {
  endpoint: () => URL;
  prepare?: () => Promise<void>;
  onOpen?: () => void;
  onMessage: (event: MessageEvent) => void;
  onClose?: (event: CloseEvent) => boolean;
  onOffline?: () => void;
};

/** Reconnects until disposed or the close handler returns false. An offline handler opts into closing on network loss. */
export function connectWebSocket({ endpoint, prepare, onOpen, onMessage, onClose, onOffline }: SocketOptions) {
  let disposed = false;
  let connecting = false;
  let socket: WebSocket | undefined;
  let retry: number | undefined;

  function close() {
    window.clearTimeout(retry);
    const current = socket;
    socket = undefined;
    current?.close();
  }

  function offline() {
    close();
    onOffline?.();
  }

  function stop() {
    disposed = true;
    window.removeEventListener('online', connect);
    window.removeEventListener('offline', offline);
    close();
  }

  function retryConnection() {
    if (!disposed && navigator.onLine) retry = window.setTimeout(connect, 1000);
  }

  async function connect() {
    if (disposed || connecting || socket || !navigator.onLine) return;
    connecting = true;
    window.clearTimeout(retry);
    try {
      if (prepare) await prepare();
      if (disposed || !navigator.onLine) return;
      const current = new WebSocket(endpoint());
      socket = current;
      current.onopen = () => {
        if (socket === current) onOpen?.();
      };
      current.onmessage = event => {
        if (socket === current) onMessage(event);
      };
      current.onclose = event => {
        if (socket !== current) return;
        socket = undefined;
        if (onClose?.(event) === false) stop();
        else retryConnection();
      };
    } catch {
      retryConnection();
    } finally {
      connecting = false;
    }
  }

  window.addEventListener('online', connect);
  if (onOffline) window.addEventListener('offline', offline);
  void connect();
  return stop;
}
