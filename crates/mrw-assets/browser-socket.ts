/** Resolves a WebSocket endpoint using the current page's URL and protocol. */
export function webSocketUrl(path: string, page: Pick<Location, 'href' | 'protocol'> = location) {
  const url = new URL(path, page.href);
  url.protocol = page.protocol === 'https:' ? 'wss:' : 'ws:';
  return url;
}
