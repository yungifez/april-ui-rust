import Alpine from 'alpinejs';
import focus from '@alpinejs/focus';
import dialog from './dialog.js';

Alpine.plugin(focus);
Alpine.data('dialog', dialog);
window.Alpine = Alpine;
Alpine.start();
