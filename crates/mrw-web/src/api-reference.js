const operations = document.querySelector('#operations');
const result = document.querySelector('#result');
const basePath = document.querySelector('meta[name="app-base"]').content;
const sessionPath = document.querySelector('meta[name="api-session"]').content;

try {
  const response = await fetch(document.querySelector('#openapi').href);
  if (!response.ok) throw new Error(`OpenAPI returned HTTP ${response.status}.`);
  const specification = await response.json();
  for (const [path, methods] of Object.entries(specification.paths)) {
    for (const [method, operation] of Object.entries(methods)) {
      const row = document.createElement('article');
      const title = document.createElement('strong');
      title.textContent = `${method.toUpperCase()} ${path}`;
      const details = document.createElement('details');
      const summary = document.createElement('summary');
      summary.textContent = 'Contract';
      const body = document.createElement('pre');
      body.textContent = JSON.stringify(operation, null, 2);
      details.append(summary, body);
      row.append(title, details);
      operations.append(row);
    }
  }
} catch (error) {
  result.textContent = error.message;
}

document.querySelector('#request').addEventListener('submit', async event => {
  event.preventDefault();
  try {
    const data = new FormData(event.currentTarget);
    const path = String(data.get('path'));
    const url = new URL(`${basePath}${path}`, location.origin);
    if (!path.startsWith('/api/') || url.origin !== location.origin || !url.pathname.startsWith(`${basePath}/api/`)) {
      throw new Error('Choose an API path on this server.');
    }
    const sessionResponse = await fetch(`${basePath}/${sessionPath}`);
    if (!sessionResponse.ok) throw new Error(`Session returned HTTP ${sessionResponse.status}.`);
    const session = await sessionResponse.json();
    const method = String(data.get('method'));
    const response = await fetch(url, {
      method,
      headers: { 'content-type': 'application/json', 'x-csrf-token': session.csrf_token },
      body: method === 'GET' ? undefined : String(data.get('body')),
      signal: AbortSignal.timeout(25000),
    });
    result.textContent = `${response.status}\n${await response.text()}`;
  } catch (error) {
    result.textContent = error.message;
  }
});
