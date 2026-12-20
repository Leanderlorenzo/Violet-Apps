// Minimal browser host for games authored for a 360 × 800 phone screen.
const host = document.querySelector('.os-app')
const viewport = host.parentElement
function resize() {
  const scale = Math.min(innerWidth / 360, innerHeight / 800)
  viewport.style.transform = 'scale(' + scale + ')'
}
addEventListener('resize', resize)
resize()

customElements.define('fp-sheet', class extends HTMLElement {
  show() { this.setAttribute('open', '') }
  hide() { this.removeAttribute('open') }
})
customElements.define('fp-button', class extends HTMLElement {
  connectedCallback() {
    this.setAttribute('role', 'button')
    this.tabIndex = 0
    this.onkeydown = e => {
      if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); this.click() }
    }
  }
})
customElements.define('fp-segmented', class extends HTMLElement {
  static observedAttributes = ['value']
  connectedCallback() {
    const choices = this.getAttribute('options').split(',')
    this.replaceChildren(...choices.map((name, index) => {
      const b = document.createElement('button')
      b.textContent = name
      b.onclick = () => {
        this.setAttribute('value', name)
        this.dispatchEvent(new CustomEvent('change', {detail: {index}}))
      }
      return b
    }))
    this.attributeChangedCallback()
  }
  attributeChangedCallback() {
    for (const b of this.children) b.setAttribute('aria-pressed', b.textContent === this.getAttribute('value'))
  }
})

const key = 'violet.' + host.dataset.app
let settings = {}
try { settings = JSON.parse(localStorage.getItem(key)) || {} } catch {}
const os = {
  settings,
  set(name, value) {
    settings[name] = value
    try { localStorage.setItem(key, JSON.stringify(settings)) } catch {}
  }
}
export function mount(start) {
  const game = start(host, os)
  game?.onOpen?.()
  addEventListener('pagehide', () => game?.onClose?.())
  addEventListener('pageshow', e => { if (e.persisted) game?.onOpen?.() })
}
