const opening = document.getElementById('startup')
const status = document.getElementById('startup-status')
const retry = opening.querySelector('form')
const labels = JSON.parse(document.getElementById('startup-languages').textContent)
let savedLanguage
try {
  savedLanguage = localStorage.getItem(opening.dataset.languageKey)
} catch {
  // Browsers can block access to local storage.
}
const browserLanguages = opening.dataset.browserLanguages === 'true'
  ? [...(navigator.languages || []), navigator.language]
  : []
const language = [savedLanguage, ...browserLanguages, opening.dataset.defaultLanguage]
  .filter(Boolean).map(code => code.toLowerCase().split(/[-_]/)[0])
  .find(code => Object.hasOwn(labels, code)) || Object.keys(labels)[0]
document.documentElement.lang = language
status.textContent = labels[language].loading
retry.querySelector('button').textContent = labels[language].retry
retry.addEventListener('submit', event => {
  event.preventDefault()
  location.reload()
})
window.addEventListener('mrw-startup-ready', () => { opening.hidden = true }, { once: true })

try {
  const entry = await import(new URL(opening.dataset.entry, import.meta.url))
  if (opening.dataset.wasm) {
    await entry.default({ module_or_path: new URL(opening.dataset.wasm, import.meta.url) })
  }
} catch (error) {
  opening.dataset.state = 'failed'
  status.setAttribute('role', 'alert')
  status.textContent = labels[language].failed
  console.error(error)
}
