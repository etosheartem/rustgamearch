(action, data) => {
  if (location.origin !== 'https://chatgpt.com') return 'origin';
  const one = (selector, parent = document) => {
    const found = parent.querySelectorAll(selector);
    return found.length === 1 ? found[0] : null;
  };
  if (document.querySelector('[data-testid="usage-limit-error"],[data-testid="quota-error"]')) return 'limit';
  if (document.querySelector('[data-testid="composer-error"],[data-testid="message-error"]')) return 'error';
  if (!document.querySelector('[data-testid="end-voice-mode-button"],[data-testid="voice-mode-composer"],button[aria-label="Завершить голосовой режим"],button[aria-label="End voice mode"]')) return 'voice';
  const box = one('#prompt-textarea') || one('textarea#mobile-composer-prompt') || one('form[data-chatgpt-composer] [role=textbox][contenteditable=true]') || one('[data-testid=voice-mode-composer][contenteditable=true]');
  const form = box?.closest('form');
  if (!form || box.matches(':disabled,[aria-disabled=true]')) return 'form';
  const preview = form.querySelector('[data-testid="file-thumbnail"],[data-testid="file-thumbnail-container"],[data-testid="attachment"],[data-testid^="composer-attachment"],[data-testid*="attachment-preview"],[data-testid="remove-file-button"],img[src^="blob:"]');
  if (action === 'confirm') return preview ? 'wait' : 'done';
  if (document.querySelector('[data-testid="stop-button"],[data-testid="voice-speaking"],[data-testid="user-speaking"]') ||
      [...document.querySelectorAll('audio,video')].some(m => !m.paused && !m.ended && !m.muted && m.volume > 0)) return 'busy';
  if ((box.value ?? box.textContent).trim()) return 'draft';
  if (action === 'submit') {
    if (window.__rgaForm !== form || window.__rgaPath !== location.pathname || form.querySelectorAll('[data-testid="remove-file-button"]').length > 1) return 'draft';
    const send = one('button[data-testid="send-button"],button[type=submit][aria-label="Отправить сообщение"],button[type=submit][aria-label="Send message"],form[data-chatgpt-composer] button[type=submit]', form);
    if (!preview || !send || send.disabled || send.getAttribute('aria-disabled') === 'true') return 'wait';
    delete window.__rgaForm;
    send.click();
    return 'clicked';
  }
  if (preview) return 'draft';
  if (action === 'probe') return 'ready';
  const select = 'input[type=file]:not(:disabled)';
  const input = one('#octane-mobile-composer-photos-input:not(:disabled)', form) || one(select, form) || one(select) || one('input[type=file][accept*="image"]:not(:disabled)');

  const dt = new DataTransfer();
  dt.items.add(new File([Uint8Array.from(atob(data), c => c.charCodeAt(0))], 'rga.jpg', {type:'image/jpeg'}));
  window.__rgaForm = form;
  window.__rgaPath = location.pathname;
  if (!input) {
    box.dispatchEvent(new ClipboardEvent('paste', {bubbles:true, cancelable:true, clipboardData:dt}));
    return 'attached';
  }
  input.files = dt.files;
  input.dispatchEvent(new Event('change', {bubbles:true}));
  return 'attached';
}
