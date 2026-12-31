import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { MissingMountPointError } from './lib/shell/error/missing-mount-point-error';

const MOUNT_POINT_ID = 'app';
const target = document.getElementById(MOUNT_POINT_ID);
if (!target) throw new MissingMountPointError(MOUNT_POINT_ID);
mount(App, { target });

// Only cache the hosted web application's own static assets, never user data.
if (import.meta.env.PROD && import.meta.env.MODE !== 'native' && 'serviceWorker' in navigator) {
  const register = () => {
    void navigator.serviceWorker.register(new URL('./sw.js', document.baseURI))
      // Online use remains available without the offline installation.
      .catch(cause => console.warn('Offline installation unavailable', cause));
  };
  if (document.readyState === 'complete') register();
  else window.addEventListener('load', register, { once: true });
}
