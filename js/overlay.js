/* Hexforge overlay: transparent comp HUD shared by the page and PiP window. */
(function () {
  'use strict';

  const HF = window.Hexforge;
  const store = HF.store;

  const ICONS = {
    close:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    gear:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 8.2a3.8 3.8 0 1 0 0 7.6 3.8 3.8 0 0 0 0-7.6Zm8 3.8-2.1-.7a6.4 6.4 0 0 0-.5-1.2l1-2-1.5-1.5-2 1a6.4 6.4 0 0 0-1.2-.5L13 5h-2l-.7 2.1a6.4 6.4 0 0 0-1.2.5l-2-1L5.6 8.1l1 2a6.4 6.4 0 0 0-.5 1.2L4 12v2l2.1.7c.1.4.3.8.5 1.2l-1 2 1.5 1.5 2-1c.4.2.8.4 1.2.5L11 21h2l.7-2.1c.4-.1.8-.3 1.2-.5l2 1 1.5-1.5-1-2c.2-.4.4-.8.5-1.2L20 14Z" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>',
    compact:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    pip:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="12" y="11" width="7" height="6" rx="1" fill="currentColor"/></svg>',
    edit:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m5 19 1-4L16.5 4.5a2.1 2.1 0 0 1 3 3L9 18l-4 1Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/></svg>'
  };

  function icon(name) {
    return ICONS[name] || '';
  }

  function escape(value) {
    return HF.escapeHtml(value);
  }

  function itemListHtml(items) {
    if (!items.length) {
      return `<div class="ov-item-empty">Sin items definidos</div>`;
    }
    return items
      .map(
        (item) => `
        <li class="ov-item">
          ${HF.itemImg(item.slug, 'ov-item-img', item.name)}
          <span class="ov-item-name">${escape(item.name)}</span>
        </li>`
      )
      .join('');
  }

  function traitsHtml(champ) {
    const traits = HF.championTraits(champ);
    return traits
      .map(
        (trait) =>
          `<span class="ov-trait ${trait.type === 'class' ? 'is-class' : 'is-origin'}"><img class="ov-trait-icon" src="${HF.traitIcon(
            trait.slug
          )}" alt="">${escape(trait.name)}</span>`
      )
      .join('');
  }

  function unitTooltipHtml(unit) {
    const champ = HF.getChampion(unit.championSlug);
    if (!champ) return '';
    const configured = (unit.items || []).map(HF.getItem).filter(Boolean);
    const recommended = (champ.recommended || []).map(HF.getItem).filter(Boolean);
    const star = HF.clamp(Number(unit.star) || 2, 1, 3);

    return `
      <div class="ov-tip-head">
        <div class="ov-tip-portrait">
          ${HF.championImg(champ.slug, 'ov-tip-img')}
        </div>
        <div class="ov-tip-title">
          <strong>${escape(champ.name)}</strong>
          <span>${HF.costLabel(champ.cost)}g · ${'★'.repeat(star)}${'☆'.repeat(3 - star)}</span>
        </div>
      </div>
      <div class="ov-tip-traits">${traitsHtml(champ)}</div>
      <div class="ov-tip-section">
        <div class="ov-tip-label"><span>Necesarios</span><em>${configured.length}/3</em></div>
        <ul class="ov-item-list">${itemListHtml(configured)}</ul>
      </div>
      <div class="ov-tip-section">
        <div class="ov-tip-label"><span>Recomendados</span><em>Genéricos</em></div>
        <ul class="ov-item-list">${itemListHtml(recommended)}</ul>
      </div>
    `;
  }

  function createOverlay(compId, options) {
    const opts = options || {};
    const mode = opts.mode || 'inline';
    let comp = store.getComp(compId) || store.getLastComp();
    let activeCompId = comp ? comp.id : compId;
    let stageId = comp ? store.getOverlayStage(comp.id) : 'late';
    let hoverIndex = null;
    let pinned = false;
    let settingsOpen = false;
    let destroyed = false;
    let hideTimer = null;

    const el = document.createElement('div');
    el.className = `overlay-shell mode-${mode}`;
    el.innerHTML = `
      <header class="ov-head">
        <span class="ov-drag" aria-hidden="true" title="Arrastrar overlay" data-tauri-drag-region></span>
        <div class="ov-stagebar" role="tablist" aria-label="Etapa de la partida"></div>
        <div class="ov-actions">
          <button type="button" class="ov-btn" data-act="settings" title="Ajustes del overlay" aria-expanded="false">${icon(
            'gear'
          )}</button>
          <button type="button" class="ov-btn ov-btn-close" data-act="close" title="Cerrar overlay">${icon(
            'close'
          )}</button>
        </div>
      </header>
      <div class="ov-main">
        <div class="ov-board-wrap">
          <div class="ov-board" role="group" aria-label="Tablero de la composición"></div>
          <div class="ov-empty" hidden></div>
        </div>
        <div class="ov-tip" hidden></div>
      </div>
      <section class="ov-settings" hidden aria-label="Ajustes del overlay">
        <div class="ov-setting-row ov-comp-row">
          <label for="ov-comp">Comp</label>
          <select id="ov-comp" data-comp-select aria-label="Cambiar composición"></select>
        </div>
        <div class="ov-setting-row">
          <label for="ov-alpha">Fondo</label>
          <input id="ov-alpha" type="range" min="25" max="100" step="1" data-setting="alpha">
          <output data-out="alpha"></output>
        </div>
        <div class="ov-setting-row">
          <label for="ov-scale">Tamaño</label>
          <input id="ov-scale" type="range" min="75" max="150" step="5" data-setting="scale">
          <output data-out="scale"></output>
        </div>
        <div class="ov-setting-row ov-setting-actions">
          <button type="button" class="ov-small-btn" data-act="reset">Restablecer</button>
          <button type="button" class="ov-small-btn" data-act="pip">Siempre visible</button>
        </div>
      </section>
    `;

    const stagebar = el.querySelector('.ov-stagebar');
    const boardEl = el.querySelector('.ov-board');
    const emptyEl = el.querySelector('.ov-empty');
    const tipEl = el.querySelector('.ov-tip');
    const settingsEl = el.querySelector('.ov-settings');
    const compSelect = el.querySelector('[data-comp-select]');
    const alphaInput = el.querySelector('[data-setting="alpha"]');
    const scaleInput = el.querySelector('[data-setting="scale"]');
    const alphaOut = el.querySelector('[data-out="alpha"]');
    const scaleOut = el.querySelector('[data-out="scale"]');
    const pipBtn = el.querySelector('[data-act="pip"]');

    function refreshComp() {
      comp = store.getComp(activeCompId) || store.getLastComp();
      if (comp) {
        activeCompId = comp.id;
        stageId = store.getOverlayStage(comp.id);
      }
    }

    function applyVisualSettings() {
      const alpha = store.state.settings.overlayAlpha;
      const scale = store.state.settings.overlayScale;
      el.style.setProperty('--ov-alpha', String(alpha));
      el.style.zoom = String(scale);
      alphaInput.value = String(Math.round(alpha * 100));
      scaleInput.value = String(Math.round(scale * 100));
      alphaOut.textContent = `${Math.round(alpha * 100)}%`;
      scaleOut.textContent = `${Math.round(scale * 100)}%`;
    }

    function renderStages() {
      stagebar.innerHTML = HF.STAGES.map(
        (stage) =>
          `<button type="button" role="tab" class="ov-stage ${
            stageId === stage.id ? 'is-active' : ''
          }" data-stage="${stage.id}" aria-selected="${stageId === stage.id}">
            <span>${stage.short}</span>
          </button>`
      ).join('');
    }

    function renderBoard() {
      if (!comp) {
        boardEl.innerHTML = '';
        emptyEl.hidden = false;
        emptyEl.innerHTML = '<strong>Sin composición</strong>';
        return;
      }
      const stage = comp.stages[stageId] || HF.emptyStage();
      const units = HF.boardUnits(stage.board);

      boardEl.innerHTML = Array.from({ length: HF.BOARD_SIZE }, (_, index) => {
        const unit = stage.board[index];
        if (!unit) {
          return `<div class="ov-cell is-empty" data-index="${index}" aria-hidden="true"></div>`;
        }
        const champ = HF.getChampion(unit.championSlug);
        if (!champ) return `<div class="ov-cell is-empty" data-index="${index}"></div>`;
        const items = (unit.items || []).slice(0, 3);
        return `<div class="ov-cell has-champ ${HF.costClass(champ.cost)}" data-index="${index}" tabindex="0" role="button" aria-label="${escape(
          champ.name
        )}, ${unit.star || 2} estrellas">
          <span class="ov-hex-fill"></span>
          ${HF.championImg(champ.slug, 'ov-champ-img')}
          <span class="ov-stars">${'★'.repeat(unit.star || 2)}</span>
          <span class="ov-cost ${HF.costClass(champ.cost)}">${HF.costLabel(champ.cost)}</span>
          ${
            items.length
              ? `<span class="ov-items-row">${items
                  .map((slug) => {
                    const item = HF.getItem(slug);
                    return item
                      ? HF.itemImg(item.slug, 'ov-mini-item', item.name)
                      : '';
                  })
                  .join('')}</span>`
              : ''
          }
        </div>`;
      }).join('');

      emptyEl.hidden = units.length > 0;
      if (!units.length) {
        emptyEl.innerHTML = '<strong>Etapa vacía</strong>';
      }

      if (hoverIndex != null) {
        const stillThere = boardEl.querySelector(`.ov-cell[data-index="${hoverIndex}"]`);
        if (!stillThere || stillThere.classList.contains('is-empty')) hideTooltip();
        else showTooltip(hoverIndex, pinned);
      }
    }

    function render() {
      if (destroyed) return;
      refreshComp();
      if (comp) {
        const valid = HF.STAGES.some((stage) => stage.id === stageId);
        if (!valid) stageId = store.getOverlayStage(comp.id);
      }
      renderStages();
      renderBoard();
      compSelect.innerHTML = store.state.comps
        .map(
          (entry) =>
            `<option value="${entry.id}"${comp && entry.id === comp.id ? ' selected' : ''}>${escape(
              entry.name
            )}</option>`
        )
        .join('');
      applyVisualSettings();
      if (pipBtn) {
        pipBtn.hidden =
          !('documentPictureInPicture' in window) ||
          mode === 'pip' ||
          !!window.hexforgeDesktop;
      }
      el.classList.toggle('is-settings', settingsOpen);
      settingsEl.hidden = !settingsOpen;
    }

    function positionTooltip(cell) {
      tipEl.hidden = false;
      tipEl.style.width = '';
      const shellRect = el.getBoundingClientRect();
      const ratio = shellRect.width / (el.offsetWidth || 1) || 1;
      const shellW = el.offsetWidth;
      const shellH = el.offsetHeight;
      const cellRect = cell.getBoundingClientRect();
      const cellLeft = (cellRect.left - shellRect.left) / ratio;
      const cellRight = (cellRect.right - shellRect.left) / ratio;
      const cellTop = (cellRect.top - shellRect.top) / ratio;
      const cellBottom = (cellRect.bottom - shellRect.top) / ratio;
      const cellCenterX = (cellLeft + cellRight) / 2;
      const cellCenterY = (cellTop + cellBottom) / 2;
      const margin = 5;
      const edge = 4;
      const maxWidth = 268;

      const leftSpace = cellLeft - margin - edge;
      const rightSpace = shellW - cellRight - margin - edge;

      // Prefer a side placement so the hovered champion stays visible.
      if (Math.max(leftSpace, rightSpace) >= 150) {
        const useRight = rightSpace >= leftSpace;
        const width = Math.min(maxWidth, Math.max(150, useRight ? rightSpace : leftSpace));
        tipEl.style.width = `${width}px`;
        const measured = tipEl.getBoundingClientRect();
        const height = measured.height / ratio;
        const left = useRight ? cellRight + margin : cellLeft - margin - width;
        const minTop = 34;
        const maxTop = shellH - height - edge;
        let top = cellCenterY - height / 2;
        if (maxTop >= minTop) top = HF.clamp(top, minTop, maxTop);
        else top = edge;
        tipEl.style.left = `${left}px`;
        tipEl.style.top = `${top}px`;
        return;
      }

      const width = Math.min(maxWidth, shellW - edge * 2);
      tipEl.style.width = `${width}px`;
      const measured = tipEl.getBoundingClientRect();
      const height = measured.height / ratio;
      let left = HF.clamp(cellCenterX - width / 2, edge, Math.max(edge, shellW - width - edge));
      let top = cellTop - height - margin;
      if (top < edge) top = cellBottom + margin;
      top = HF.clamp(top, edge, Math.max(edge, shellH - height - edge));
      tipEl.style.left = `${left}px`;
      tipEl.style.top = `${top}px`;
    }

    function showTooltip(index, pin) {
      if (!comp) return;
      const stage = comp.stages[stageId];
      const unit = stage && stage.board[index];
      if (!unit) return;
      hoverIndex = index;
      pinned = !!pin;
      tipEl.innerHTML = unitTooltipHtml(unit);
      tipEl.classList.toggle('is-pinned', pinned);
      const cell = boardEl.querySelector(`.ov-cell[data-index="${index}"]`);
      if (!cell) return;
      positionTooltip(cell);
      boardEl.querySelectorAll('.ov-cell.is-hover').forEach((node) => node.classList.remove('is-hover'));
      cell.classList.add('is-hover');
    }

    function hideTooltip() {
      if (pinned) return;
      hoverIndex = null;
      tipEl.hidden = true;
      tipEl.innerHTML = '';
      boardEl.querySelectorAll('.ov-cell.is-hover').forEach((node) => node.classList.remove('is-hover'));
    }

    function scheduleHide() {
      clearTimeout(hideTimer);
      hideTimer = setTimeout(hideTooltip, 120);
    }

    function closeSelf() {
      if (typeof opts.onClose === 'function') opts.onClose();
    }

    // Events
    stagebar.addEventListener('click', (event) => {
      const button = event.target.closest('[data-stage]');
      if (!button || !comp) return;
      stageId = button.dataset.stage;
      store.setOverlayStage(comp.id, stageId);
      pinned = false;
      hideTooltip();
      render();
    });

    boardEl.addEventListener('mouseover', (event) => {
      const cell = event.target.closest('.ov-cell.has-champ');
      if (!cell || cell.contains(event.relatedTarget)) return;
      clearTimeout(hideTimer);
      showTooltip(Number(cell.dataset.index), pinned);
    });

    boardEl.addEventListener('mouseout', (event) => {
      const cell = event.target.closest('.ov-cell.has-champ');
      if (!cell) return;
      if (cell.contains(event.relatedTarget)) return;
      scheduleHide();
    });

    boardEl.addEventListener('mouseleave', () => {
      if (!pinned) scheduleHide();
    });

    boardEl.addEventListener('click', (event) => {
      const cell = event.target.closest('.ov-cell.has-champ');
      if (!cell) {
        pinned = false;
        hideTooltip();
        return;
      }
      const index = Number(cell.dataset.index);
      if (pinned && hoverIndex === index) {
        pinned = false;
        hideTooltip();
      } else {
        showTooltip(index, true);
      }
    });

    boardEl.addEventListener('focusin', (event) => {
      const cell = event.target.closest('.ov-cell.has-champ');
      if (cell) showTooltip(Number(cell.dataset.index), true);
    });

    boardEl.addEventListener('focusout', () => {
      if (!pinned) scheduleHide();
    });

    el.addEventListener('click', (event) => {
      const action = event.target.closest('[data-act]');
      if (!action) return;
      const act = action.dataset.act;
      if (act === 'close') closeSelf();
      if (act === 'settings') {
        settingsOpen = !settingsOpen;
        action.setAttribute('aria-expanded', String(settingsOpen));
        settingsEl.hidden = !settingsOpen;
        el.classList.toggle('is-settings', settingsOpen);
      }
      if (act === 'reset') {
        store.setSettings({ overlayAlpha: 0.58, overlayScale: 1 });
        applyVisualSettings();
      }
      if (act === 'pip') {
        HF.overlay
          .openPiP(comp ? comp.id : compId)
          .then(() => closeSelf())
          .catch((error) => {
            console.error(error);
            HF.toast('Tu navegador no permitió abrir la ventana flotante.', 'error');
          });
      }
    });

    compSelect.addEventListener('change', () => {
      const next = store.getComp(compSelect.value);
      if (!next) return;
      activeCompId = next.id;
      stageId = store.getOverlayStage(next.id);
      pinned = false;
      hideTooltip();
      store.state.settings.lastCompId = next.id;
      store.save({ broadcast: false });
      if (mode === 'standalone') {
        try {
          history.replaceState(null, '', `#/overlay/${encodeURIComponent(next.id)}`);
        } catch (error) {
          /* noop */
        }
      }
      render();
    });

    alphaInput.addEventListener('input', () => {
      const value = Number(alphaInput.value) / 100;
      el.style.setProperty('--ov-alpha', String(value));
      alphaOut.textContent = `${Math.round(value * 100)}%`;
    });

    alphaInput.addEventListener('change', () => {
      store.setSettings({ overlayAlpha: Number(alphaInput.value) / 100 });
    });

    scaleInput.addEventListener('input', () => {
      const value = Number(scaleInput.value) / 100;
      el.style.zoom = String(value);
      scaleOut.textContent = `${Math.round(value * 100)}%`;
    });

    scaleInput.addEventListener('change', () => {
      store.setSettings({ overlayScale: Number(scaleInput.value) / 100 });
    });

    function onKey(event) {
      if (event.key === 'Escape') {
        settingsOpen = false;
        settingsEl.hidden = true;
        pinned = false;
        hideTooltip();
      }
      if (event.key === '1' || event.key === '2' || event.key === '3') {
        const index = Number(event.key) - 1;
        const stage = HF.STAGES[index];
        if (stage && comp) {
          stageId = stage.id;
          store.setOverlayStage(comp.id, stageId);
          render();
        }
      }
    }

    el.addEventListener('keydown', onKey);

    const unsubscribe = store.subscribe((detail) => {
      if (detail.type === 'external') refreshComp();
      render();
    });

    render();

    return {
      el,
      render,
      destroy() {
        destroyed = true;
        clearTimeout(hideTimer);
        unsubscribe();
        el.remove();
      },
      setComp(nextId) {
        const next = store.getComp(nextId);
        if (!next) return false;
        activeCompId = next.id;
        stageId = store.getOverlayStage(next.id);
        pinned = false;
        hideTooltip();
        render();
        return true;
      },
      getComp: () => comp
    };
  }

  let pipState = null;

  function copyStyles(targetWindow) {
    const head = targetWindow.document.head;
    document.querySelectorAll('link[rel="stylesheet"]').forEach((link) => {
      const clone = targetWindow.document.createElement('link');
      clone.rel = 'stylesheet';
      clone.href = link.href;
      head.appendChild(clone);
    });
    document.querySelectorAll('style').forEach((style) => {
      const clone = targetWindow.document.createElement('style');
      clone.textContent = style.textContent;
      head.appendChild(clone);
    });
    const base = targetWindow.document.createElement('style');
    base.textContent = `
      html, body { background: transparent !important; margin: 0 !important; padding: 0 !important; overflow: hidden !important; }
      body.pip-window { width: 100vw; height: 100vh; }
      body.pip-window .overlay-shell { width: 100vw; min-height: 100vh; border-radius: 0; border: 0; box-shadow: none; }
    `;
    head.appendChild(base);
  }

  async function openPiP(compId) {
    if (!('documentPictureInPicture' in window)) {
      throw new Error('Document Picture-in-Picture no está disponible.');
    }
    if (pipState && pipState.window && !pipState.window.closed) {
      pipState.window.focus();
      if (compId && pipState.overlay) pipState.overlay.setComp(compId);
      return pipState.window;
    }
    const target = store.getComp(compId) || store.getLastComp();
    if (!target) {
      HF.toast('Primero crea o selecciona una composición.', 'error');
      return null;
    }
    const pipWindow = await window.documentPictureInPicture.requestWindow({
      width: 380,
      height: 300,
      disallowReturnToOpener: true
    });
    copyStyles(pipWindow);
    pipWindow.document.title = ' ';
    pipWindow.document.body.className = 'pip-window';
    pipWindow.document.body.setAttribute('data-theme', 'hexforge');

    const overlay = createOverlay(target.id, {
      mode: 'pip',
      onClose: () => pipWindow.close()
    });
    pipWindow.document.body.append(overlay.el);
    pipState = { window: pipWindow, overlay };

    pipWindow.addEventListener('pagehide', () => {
      overlay.destroy();
      pipState = null;
      if (HF.overlay && typeof HF.overlay.onPiPClosed === 'function') HF.overlay.onPiPClosed();
    });

    return pipWindow;
  }

  function overlayUrl(compId) {
    const target = store.getComp(compId) || store.getLastComp();
    if (!target) return null;
    return `${location.pathname.split('/').pop() || 'index.html'}#/overlay/${encodeURIComponent(
      target.id
    )}`;
  }

  function openOverlayWindow(compId) {
    const url = overlayUrl(compId);
    if (!url) {
      HF.toast('Primero crea o selecciona una composición.', 'error');
      return null;
    }
    const win = window.open(
      url,
      'hexforge-overlay',
      'popup=yes,width=380,height=300,left=20,top=20,resizable=yes'
    );
    if (win) {
      try {
        win.focus();
      } catch (error) {
        /* noop */
      }
    } else {
      HF.toast('El navegador bloqueó la ventana emergente.', 'error');
    }
    return win;
  }

  let inlinePreview = null;

  function mountInlinePreview(compId) {
    const target = store.getComp(compId) || store.getLastComp();
    if (!target) return null;
    if (inlinePreview) inlinePreview.destroy();

    const holder = document.createElement('div');
    holder.className = 'inline-overlay-holder';
    const note = document.createElement('div');
    note.className = 'inline-overlay-note';
    note.innerHTML =
      '<strong>Vista previa local</strong><span>Para jugar usa «Ventana» o «Siempre visible». No espera a la partida.</span>';
    holder.appendChild(note);

    let destroyed = false;
    const overlay = createOverlay(target.id, {
      mode: 'inline',
      onClose: () => destroy()
    });
    holder.appendChild(overlay.el);
    document.body.appendChild(holder);

    function destroy() {
      if (destroyed) return;
      destroyed = true;
      overlay.destroy();
      holder.remove();
      if (inlinePreview && inlinePreview.destroy === destroy) inlinePreview = null;
    }

    inlinePreview = { destroy };
    return inlinePreview;
  }

  function showFallbackDialog(compId) {
    const target = store.getComp(compId) || store.getLastComp();
    if (!target) return;
    document.querySelectorAll('dialog.overlay-fallback-dialog').forEach((dialog) => dialog.remove());
    const url = overlayUrl(target.id);
    const root = document.getElementById('modal-root') || document.body;
    const dialog = document.createElement('dialog');
    dialog.className = 'hf-dialog overlay-fallback-dialog';
    dialog.innerHTML = `
      <form method="dialog" class="dialog-card">
        <div class="dialog-eyebrow">OVERLAY</div>
        <h2>Tu navegador no abrió la ventana flotante</h2>
        <p>El overlay no espera a la partida: se abre al pulsar el botón. El navegador bloqueó la ventana automática, así que elige cómo mostrarlo ahora.</p>
        <div class="overlay-fallback-actions">
          <a class="gold-btn" href="${HF.escapeAttr(url)}" target="_blank" rel="noopener">Abrir overlay en ventana</a>
          <button type="button" class="ghost-btn" data-inline-preview>Vista previa aquí</button>
          <button value="cancel" class="ghost-btn">Cancelar</button>
        </div>
        <p class="overlay-fallback-note">En la ventana del overlay pulsa «Siempre visible» para intentar fijarlo sobre el juego. Usa TFT en ventana sin bordes.</p>
      </form>`;
    root.appendChild(dialog);
    dialog.querySelector('[data-inline-preview]').addEventListener('click', () => {
      mountInlinePreview(target.id);
      dialog.close();
    });
    dialog.addEventListener('close', () => dialog.remove());
    dialog.showModal();
  }

  async function launch(compId) {
    const target = store.getComp(compId) || store.getLastComp();
    if (!target) {
      HF.toast('Primero crea o selecciona una composición.', 'error');
      return { mode: 'none' };
    }

    if (window.hexforgeDesktop && window.hexforgeDesktop.openOverlay) {
      store.state.settings.lastCompId = target.id;
      store.save({ broadcast: false });
      await window.hexforgeDesktop.openOverlay(target.id);
      HF.toast('Overlay de escritorio abierto.');
      return { mode: 'desktop' };
    }

    if (!('documentPictureInPicture' in window)) {
      const win = openOverlayWindow(target.id);
      if (win) {
        HF.toast('Overlay abierto en una ventana. Pulsa «Siempre visible» dentro si tu navegador lo permite.');
        return { mode: 'window', win };
      }
      showFallbackDialog(target.id);
      return { mode: 'dialog' };
    }

    try {
      const win = await openPiP(target.id);
      if (win) {
        await new Promise((resolve) => setTimeout(resolve, 350));
        if (!win.closed) {
          HF.toast('Overlay flotante abierto. Arrástralo donde quieras.');
          return { mode: 'pip', win };
        }
        HF.toast('La ventana flotante se cerró. Elige cómo abrir el overlay.');
        showFallbackDialog(target.id);
        return { mode: 'dialog' };
      }
    } catch (error) {
      console.error('No se pudo abrir Document PiP:', error);
    }

    const win = openOverlayWindow(target.id);
    if (win) {
      HF.toast('No se pudo fijar siempre visible; abrí el overlay en una ventana.');
      return { mode: 'window', win };
    }
    showFallbackDialog(target.id);
    return { mode: 'dialog' };
  }

  function mountStandalone(container, compId, options) {
    const opts = options || {};
    document.body.classList.add('overlay-route');
    document.body.classList.toggle('obs-mode', !!opts.obs);
    document.body.classList.toggle('desktop-overlay', !!opts.desktop);
    container.innerHTML = '';
    const page = document.createElement('div');
    page.className = 'standalone-overlay-page';
    page.setAttribute('role', 'main');

    const holder = document.createElement('div');
    holder.className = 'standalone-overlay-holder';
    page.appendChild(holder);
    container.appendChild(page);

    const overlay = createOverlay(compId, {
      mode: 'standalone',
      onClose: () => {
        if (window.hexforgeDesktop && window.hexforgeDesktop.closeOverlay) {
          window.hexforgeDesktop.closeOverlay();
        } else if (window.opener) window.close();
        else location.hash = '#/';
      }
    });
    holder.appendChild(overlay.el);

    return {
      destroy() {
        overlay.destroy();
        document.body.classList.remove('overlay-route');
        document.body.classList.remove('obs-mode');
        document.body.classList.remove('desktop-overlay');
        container.innerHTML = '';
      }
    };
  }

  HF.overlay = {
    createOverlay,
    mountStandalone,
    launch,
    openPiP,
    openOverlayWindow,
    showFallbackDialog,
    mountInlinePreview,
    isPiPOpen: () => !!(pipState && pipState.window && !pipState.window.closed),
    focusPiP: () => {
      if (pipState && pipState.window && !pipState.window.closed) pipState.window.focus();
    }
  };
})();
