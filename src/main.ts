import './styles/global.css';
import App from './App.svelte';

// Detect macOS for platform-specific UI (dialog X button position, etc.)
if (navigator.platform.toLowerCase().includes('mac')) {
  document.body.classList.add('macos');
}

const app = new App({ target: document.getElementById('app')! });

export default app;
