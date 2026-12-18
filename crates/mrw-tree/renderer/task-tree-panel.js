/** Mounts an interactive drawing and its print representation in a browser application. */
export function mountTreePanel(container, options) {
  const document = container.ownerDocument;
  const translate = options.translate ?? (text => text);
  const section = document.createElement('section');
  section.className = 'bubble-view';
  section.setAttribute('aria-label', options.label);
  const tree = document.createElement('task-tree-view');
  tree.className = 'task-tree-host';
  tree.setAttribute('aria-label', options.drawingLabel);
  const error = document.createElement('p');
  error.className = 'drawing-error';
  error.setAttribute('role', 'alert');
  const message = document.createTextNode('');
  const retry = document.createElement('button');
  retry.type = 'button';
  retry.textContent = options.retryLabel;
  error.hidden = true;
  error.append(message, retry);
  const print = document.createElement('img');
  print.className = 'print-diagram';
  print.alt = options.printLabel;
  const empty = document.createElement('p');
  empty.className = 'print-notice';
  empty.textContent = options.emptyPrintLabel;
  section.append(tree, error);
  container.replaceChildren(section);

  let current;
  let pending;
  let connection;
  let disposed = false;

  function report(text) {
    message.textContent = text;
    error.hidden = !text;
  }

  function receive(event) {
    if (disposed) return;
    if (event.action === 'ready') connection?.sync(current);
    else if (event.action === 'updated') report('');
    else if (event.action === 'error') report(event.message ?? options.loadError);
    else options.onEvent(event);
  }

  async function load(url) {
    pending?.controller.abort();
    const controller = new AbortController();
    pending = { url, controller };
    try {
      const response = await options.fetch(url, { signal: controller.signal });
      if (!response.ok) throw new Error(options.loadError);
      const parsed = new DOMParser().parseFromString(await response.text(), 'text/html');
      const data = parsed.getElementById('task-tree-data');
      if (!data) throw new Error(options.missingData);
      if (controller.signal.aborted || disposed) return;
      tree.setDocument(JSON.parse(data.textContent ?? ''));
      const style = document.createElement('style');
      style.textContent = applicationTreeStyles;
      tree.shadowRoot.append(style);
      const root = tree.shadowRoot;
      for (const element of root.querySelectorAll('.tree-document header h1, .tree-document aside h2')) {
        element.textContent = translate(element.textContent.trim());
      }
      for (const element of root.querySelectorAll('#path[aria-label], #svg[aria-label]')) {
        element.setAttribute('aria-label', translate(element.getAttribute('aria-label')));
      }
      connection = connectOriginalTree(tree, { url, emit: receive, translate });
      connection.sync(current);
      report('');
    } catch (failure) {
      if (!controller.signal.aborted && !disposed) report(failure.message);
    } finally {
      if (pending?.controller === controller) pending = null;
    }
  }

  retry.onclick = () => {
    if (!current?.identities.length) return;
    if (connection) connection.sync(current);
    else void load(current.url);
  };

  return {
    update(state) {
      const changed = current?.url !== state.url;
      current = state;
      if (state.printUrl) {
        empty.remove();
        if (print.getAttribute('src') !== state.printUrl) print.setAttribute('src', state.printUrl);
        if (!print.isConnected) section.append(print);
      } else {
        print.remove();
        print.removeAttribute('src');
        if (!empty.isConnected) section.append(empty);
      }
      if (!state.identities.length) {
        pending?.controller.abort();
        return;
      }
      if (connection) connection.sync(state);
      else if (changed && pending?.url !== state.url) void load(state.url);
    },
    dispose() {
      disposed = true;
      pending?.controller.abort();
      connection?.dispose();
      tree.dispose();
      section.remove();
    },
  };
}
