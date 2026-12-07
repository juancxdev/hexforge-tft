/* Hexforge app: router, library, comp builder and overlay entry points. */
(function () {
  'use strict';

  const HF = window.Hexforge;
  const store = HF.store;
  const appEl = document.getElementById('app');
  const importInput = document.getElementById('import-input');

  const ICONS = {
    arrow:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5 8 12l7 7" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>',
    plus:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    search:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m16 16 4 4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>',
    trash:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 7h14M9 7V5h6v2m-8 0 1 13h8l1-13M10 11v5M14 11v5" fill="none" stroke="currentColor" stroke-width="1.55" stroke-linecap="round"/></svg>',
    copy:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="8" y="8" width="11" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.55"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="1.55"/></svg>',
    overlay:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2.2" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M7 8h7M7 11h5" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/><rect x="13" y="12" width="6" height="5" rx="1" fill="currentColor"/></svg>',
    window:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.6"/><path d="M3 9h18M6.5 7h.01M9 7h.01" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>',
    gear:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 8.2a3.8 3.8 0 1 0 0 7.6 3.8 3.8 0 0 0 0-7.6Zm8 3.8-2.1-.7a6.4 6.4 0 0 0-.5-1.2l1-2-1.5-1.5-2 1a6.4 6.4 0 0 0-1.2-.5L13 5h-2l-.7 2.1a6.4 6.4 0 0 0-1.2.5l-2-1L5.6 8.1l1 2a6.4 6.4 0 0 0-.5 1.2L4 12v2l2.1.7c.1.4.3.8.5 1.2l-1 2 1.5 1.5 2-1c.4.2.8.4 1.2.5L11 21h2l.7-2.1c.4-.1.8-.3 1.2-.5l2 1 1.5-1.5-1-2c.2-.4.4-.8.5-1.2L20 14Z" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/></svg>',
    upload:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 16V4m0 0L8 8m4-4 4 4M5 16v3a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-3" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>',
    download:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v12m0 0 4-4m-4 4-4-4M5 19h14" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>',
    star:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.4l6.1-.9Z" fill="currentColor"/></svg>',
    x:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    spark:
      '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2l1.8 6.2L20 10l-6.2 1.8L12 18l-1.8-6.2L4 10l6.2-1.8Z" fill="currentColor"/><path d="M19 16l.9 2.1L22 19l-2.1.9L19 22l-.9-2.1L16 19l2.1-.9Z" fill="currentColor"/></svg>'
  };

  function icon(name) {
    return ICONS[name] || '';
  }

  function el(html) {
    const template = document.createElement('template');
    template.innerHTML = html.trim();
    return template.content.firstElementChild;
  }

  function downloadJson(filename, payload) {
    const blob = new Blob([JSON.stringify(payload, null, 2)], {
      type: 'application/json'
    });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  function showDialog(options) {
    return new Promise((resolve) => {
      const dialog = document.createElement('dialog');
      dialog.className = 'hf-dialog';
      dialog.innerHTML = `
        <form method="dialog" class="dialog-card">
          <div class="dialog-eyebrow">${HF.escapeHtml(options.eyebrow || 'HEXFORGE')}</div>
          <h2>${HF.escapeHtml(options.title || '')}</h2>
          <p>${HF.escapeHtml(options.message || '')}</p>
          ${options.body || ''}
          <div class="dialog-actions">
            <button value="cancel" class="ghost-btn"${options.cancelLabel === false ? ' hidden' : ''}>${
        HF.escapeHtml(options.cancelLabel || 'Cancelar')
      }</button>
            <button value="ok" class="${
              options.danger ? 'danger-btn' : 'gold-btn'
            }" autofocus>${HF.escapeHtml(options.confirmLabel || 'Aceptar')}</button>
          </div>
        </form>`;
      document.getElementById('modal-root').appendChild(dialog);
      dialog.addEventListener('close', () => {
        const ok = dialog.returnValue === 'ok';
        dialog.remove();
        resolve(ok);
      });
      dialog.addEventListener('cancel', (event) => {
        event.preventDefault();
        dialog.close('cancel');
      });
      dialog.showModal();
    });
  }

  function confirmDialog(title, message, confirmLabel, danger) {
    return showDialog({
      title,
      message,
      confirmLabel: confirmLabel || 'Confirmar',
      danger: !!danger
    });
  }

  function setPageTitle(title) {
    document.title = title ? `${title} · Hexforge` : 'Hexforge · TFT Comp Studio';
  }

  function championLabel(champ) {
    return `${champ.name} · ${champ.cost}g`;
  }

  function traitPills(champ, compact) {
    return HF.championTraits(champ)
      .map(
        (trait) =>
          `<span class="trait-pill ${trait.type === 'class' ? 'is-class' : 'is-origin'} ${
            compact ? 'is-compact' : ''
          }" title="${HF.escapeAttr(trait.description || '')}"><img class="pill-icon" src="${HF.traitIcon(
            trait.slug
          )}" alt="">${HF.escapeHtml(trait.name)}</span>`
      )
      .join('');
  }

  function itemChip(item, removable, options) {
    if (!item) {
      return `<span class="item-chip is-empty"><span class="chip-empty-plus">+</span><span>Vacío</span></span>`;
    }
    return `<span class="item-chip" title="${HF.escapeAttr(item.name)}">
      ${HF.itemImg(item.slug, 'chip-img', item.name)}
      <span class="chip-label">${HF.escapeHtml(item.name)}</span>
      ${
        removable
          ? `<button type="button" class="chip-remove" data-remove-item="${item.slug}" aria-label="Quitar ${HF.escapeAttr(
              item.name
            )}">×</button>`
          : ''
      }
    </span>`;
  }

  function stageIconSvg() {
    return '<span class="hex-bullet" aria-hidden="true"></span>';
  }

  /* ------------------------------------------------------------------ */
  /* Library                                                             */
  /* ------------------------------------------------------------------ */

  let libraryState = { search: '', sort: 'recent' };

  function libraryMatches(comp, query) {
    if (!query) return true;
    const haystack = [comp.name, comp.notes];
    for (const stage of HF.STAGES) {
      for (const unit of HF.boardUnits(comp.stages[stage.id].board)) {
        const champ = HF.getChampion(unit.championSlug);
        if (champ) haystack.push(champ.name);
        for (const trait of HF.championTraits(champ)) haystack.push(trait.name);
      }
    }
    return haystack.join(' ').toLowerCase().includes(query);
  }

  function libraryComps() {
    const query = libraryState.search.trim().toLowerCase();
    const comps = store.state.comps.filter((comp) => libraryMatches(comp, query));
    return comps.slice().sort((a, b) => {
      if (libraryState.sort === 'name') return a.name.localeCompare(b.name);
      if (libraryState.sort === 'units') {
        const size = (comp) =>
          HF.STAGES.reduce((sum, stage) => sum + HF.countFilled(comp.stages[stage.id].board), 0);
        return size(b) - size(a);
      }
      return new Date(b.updatedAt) - new Date(a.updatedAt);
    });
  }

  function compCard(comp) {
    const stagePreviews = HF.STAGES.map((stage) => {
      const board = comp.stages[stage.id].board;
      const units = HF.boardUnits(board);
      const icons = units
        .slice(0, 7)
        .map((unit) => {
          const champ = HF.getChampion(unit.championSlug);
          if (!champ) return '';
          return `<span class="preview-champ ${HF.costClass(champ.cost)}" title="${HF.escapeAttr(
            `${champ.name} · ${unit.star || 2}★`
          )}">${HF.championImg(champ.slug, 'preview-img')}</span>`;
        })
        .join('');
      const extra =
        units.length > 7 ? `<span class="preview-extra">+${units.length - 7}</span>` : '';
      return `<div class="stage-preview">
        <div class="stage-preview-head">
          <span>${stage.short}</span><em>${units.length}</em>
        </div>
        <div class="preview-icons">${
          units.length ? icons + extra : '<span class="preview-empty">Sin tablero</span>'
        }</div>
      </div>`;
    }).join('');

    const late = comp.stages.late.board;
    const lateUnits = HF.countFilled(late);
    const active =
      lateUnits > 0 ? HF.activeTraitSummary(late, 3) : HF.activeTraitSummary(comp.stages.mid.board, 3);

    return `<article class="comp-card" data-open="${comp.id}">
      <div class="comp-card-top">
        <div class="comp-title">
          <div class="comp-eyebrow">
            ${comp.isExample ? '<span class="example-badge">EJEMPLO</span>' : ''}
            <span class="comp-time">${HF.formatDate(comp.updatedAt)}</span>
          </div>
          <h2>${HF.escapeHtml(comp.name)}</h2>
        </div>
        <div class="comp-card-tools">
          <button type="button" class="icon-btn" data-duplicate="${comp.id}" title="Duplicar">${icon(
            'copy'
          )}</button>
          <button type="button" class="icon-btn danger" data-delete="${comp.id}" title="Eliminar">${icon(
            'trash'
          )}</button>
        </div>
      </div>
      <div class="comp-card-stages">${stagePreviews}</div>
      <div class="comp-card-foot">
        <div class="comp-traits">${
          active.length
            ? active
                .map(
                  (row) =>
                    `<span class="mini-trait ${row.trait.type === 'class' ? 'is-class' : 'is-origin'}"><img class="mini-trait-icon" src="${HF.traitIcon(
                      row.trait.slug
                    )}" alt="">${HF.escapeHtml(row.trait.name)}<em>${row.count}</em></span>`
                )
                .join('')
            : '<span class="muted-small">Aún sin sinergias</span>'
        }</div>
        <div class="comp-card-actions">
          <button type="button" class="ghost-btn small" data-overlay="${comp.id}">${icon(
            'overlay'
          )} Overlay</button>
          <button type="button" class="gold-btn small" data-edit="${comp.id}">Editar</button>
        </div>
      </div>
    </article>`;
  }

  function renderLibraryGrid() {
    const grid = document.getElementById('library-grid');
    if (!grid) return;
    const comps = libraryComps();
    if (!comps.length) {
      grid.innerHTML = `<div class="library-empty">
        <div class="empty-hex">${icon('spark')}</div>
        <h2>${libraryState.search ? 'No hay composiciones con esa búsqueda' : 'Tu primera composición'}</h2>
        <p>${
          libraryState.search
            ? 'Prueba con otro campeón, sinergia o nombre.'
            : 'Crea un tablero para cada etapa: temprano, medio y tardío. Todo se guarda en tu navegador.'
        }</p>
        ${
          libraryState.search
            ? '<button class="ghost-btn" data-clear-search>Limpiar búsqueda</button>'
            : `<button class="gold-btn" data-new-comp>${icon('plus')} Crear composición</button>`
        }
      </div>`;
      return;
    }
    grid.innerHTML = comps.map(compCard).join('');
  }

  function mountLibrary() {
    document.body.classList.remove('builder-route', 'overlay-route', 'obs-mode');
    setPageTitle('');
    const stats = store.stats();
    const heroComp = store.getLastComp();
    appEl.innerHTML = `
      <div class="app-shell">
        <header class="app-header">
          <a class="brand" href="#/">
            <span class="brand-mark">${hexLogo()}</span>
            <span class="brand-text"><strong>HEXFORGE</strong><small>TFT COMP STUDIO</small></span>
          </a>
          <div class="header-mid">
            <nav class="main-nav"><a class="is-active" href="#/">Biblioteca</a></nav>
            <span class="set-pill">SET 19 · PRISMATIC TOUR</span>
          </div>
          <div class="header-actions">
            <span class="local-pill" title="Los datos se guardan en localStorage">
              <span class="status-dot"></span> Local
            </span>
            <button type="button" class="ghost-btn" data-import>${icon('upload')} Importar</button>
            <button type="button" class="gold-btn" data-new-comp>${icon('plus')} Nueva composición</button>
          </div>
        </header>
        <main class="library-main">
          <section class="library-hero">
            <div class="hero-copy">
              <span class="eyebrow">TU LABORATORIO DE COMPOSICIONES</span>
              <h1>Construye.<br><em>Guarda. Juega.</em></h1>
              <p>Diseña tu tablero y tus items para juego temprano, medio y tardío. Durante la partida, abre el overlay y pasa el cursor por cada campeón.</p>
              <div class="hero-actions">
                <button type="button" class="gold-btn big" data-new-comp>${icon('plus')} Crear composición</button>
                ${
                  heroComp
                    ? `<button type="button" class="ghost-btn big" data-overlay="${heroComp.id}">${icon(
                        'overlay'
                      )} Abrir overlay</button>`
                    : ''
                }
              </div>
            </div>
            <div class="hero-stats">
              <div class="stat-card"><strong>${stats.comps}</strong><span>composiciones</span></div>
              <div class="stat-card"><strong>${stats.units}</strong><span>unidades colocadas</span></div>
              <div class="stat-card"><strong>3</strong><span>etapas por comp</span></div>
            </div>
          </section>
          <section class="library-toolbar">
            <label class="search-field">
              ${icon('search')}
              <input id="library-search" type="search" placeholder="Buscar por nombre, campeón o sinergia…" value="${HF.escapeAttr(
                libraryState.search
              )}" autocomplete="off">
            </label>
            <div class="toolbar-right">
              <label class="select-field"><span>Ordenar</span>
                <select id="library-sort">
                  <option value="recent"${libraryState.sort === 'recent' ? ' selected' : ''}>Recientes</option>
                  <option value="name"${libraryState.sort === 'name' ? ' selected' : ''}>Nombre</option>
                  <option value="units"${libraryState.sort === 'units' ? ' selected' : ''}>Más unidades</option>
                </select>
              </label>
              <button type="button" class="icon-btn" data-export title="Exportar todas las composiciones">${icon(
                'download'
              )}</button>
            </div>
          </section>
          <section class="library-grid" id="library-grid"></section>
        </main>
        <footer class="app-footer">
          <span>HEXFORGE · Herramienta no oficial. Datos del Set 19 (Mobalytics).</span>
          <span>${HF.champions.length} campeones · ${HF.items.length} objetos · ${HF.traits.length} sinergias</span>
        </footer>
      </div>`;

    renderLibraryGrid();

    appEl.querySelector('[data-import]').addEventListener('click', () => importInput.click());
    appEl.querySelectorAll('[data-new-comp]').forEach((button) => {
      button.addEventListener('click', createNewComp);
    });
    appEl.querySelector('[data-export]').addEventListener('click', () => {
      if (!store.state.comps.length) {
        HF.toast('No hay composiciones para exportar.', 'error');
        return;
      }
      downloadJson('hexforge-composiciones.json', store.exportAll());
      HF.toast('Composiciones exportadas.');
    });

    const search = document.getElementById('library-search');
    search.addEventListener('input', () => {
      libraryState.search = search.value;
      renderLibraryGrid();
    });
    document.getElementById('library-sort').addEventListener('change', (event) => {
      libraryState.sort = event.target.value;
      renderLibraryGrid();
    });

    const onLibraryClick = async (event) => {
      const clearSearch = event.target.closest('[data-clear-search]');
      if (clearSearch) {
        libraryState.search = '';
        search.value = '';
        renderLibraryGrid();
        return;
      }
      const card = event.target.closest('[data-open]');
      const edit = event.target.closest('[data-edit]');
      const duplicate = event.target.closest('[data-duplicate]');
      const remove = event.target.closest('[data-delete]');
      const overlay = event.target.closest('[data-overlay]');

      if (duplicate) {
        event.stopPropagation();
        const copy = store.duplicateComp(duplicate.dataset.duplicate);
        if (copy) {
          HF.toast('Composición duplicada.');
          renderLibraryGrid();
        }
        return;
      }
      if (remove) {
        event.stopPropagation();
        const comp = store.getComp(remove.dataset.delete);
        if (!comp) return;
        const ok = await confirmDialog(
          'Eliminar composición',
          `Se eliminará “${comp.name}” y sus tres etapas. Esta acción no se puede deshacer.`,
          'Eliminar',
          true
        );
        if (ok) {
          store.deleteComp(comp.id);
          renderLibraryGrid();
          HF.toast('Composición eliminada.');
        }
        return;
      }
      if (overlay) {
        event.stopPropagation();
        await HF.overlay.launch(overlay.dataset.overlay);
        return;
      }
      if (edit) {
        location.hash = `#/builder/${edit.dataset.edit}`;
        return;
      }
      if (card) {
        location.hash = `#/builder/${card.dataset.open}`;
      }
    };
    appEl.addEventListener('click', onLibraryClick);

    return {
      destroy() {
        appEl.removeEventListener('click', onLibraryClick);
        appEl.innerHTML = '';
      }
    };
  }

  function createNewComp() {
    const comp = store.createComp('Nueva composición');
    location.hash = `#/builder/${comp.id}`;
    setTimeout(() => {
      const input = document.querySelector('[data-comp-name]');
      if (input) {
        input.focus();
        input.select();
      }
    }, 60);
  }

  /* ------------------------------------------------------------------ */
  /* Builder                                                             */
  /* ------------------------------------------------------------------ */

  function mountBuilder(compId) {
    let comp = store.getComp(compId);
    if (!comp) {
      location.hash = '#/';
      return { destroy() {} };
    }
    document.body.classList.remove('overlay-route', 'obs-mode');
    document.body.classList.add('builder-route');
    setPageTitle(comp.name);

    const initialStage =
      HF.countFilled(comp.stages.late.board) > 0
        ? 'late'
        : HF.countFilled(comp.stages.mid.board) > 0
        ? 'mid'
        : 'early';

    const state = {
      stage: initialStage,
      mode: 'champions',
      selectedIndex: null,
      selectedChampion: null,
      selectedItem: null,
      champSearch: '',
      champCost: 'all',
      champTrait: 'all',
      champSort: 'cost',
      itemCategory: 'completed',
      itemSearch: '',
      expandedTrait: null
    };

    let saveTimer = null;
    let noteTimer = null;
    let savedFlashTimer = null;
    let pendingNoteSave = false;
    let dragKind = null;

    appEl.innerHTML = `
      <div class="builder-view">
        <header class="builder-head">
          <div class="builder-head-left">
            <a class="back-btn" href="#/" title="Volver a la biblioteca">${icon('arrow')}</a>
            <span class="mini-brand"><span class="brand-mark small">${hexLogo()}</span><span>HEXFORGE</span></span>
            <span class="head-sep"></span>
            <div class="comp-name-wrap">
              <input class="comp-name-input" data-comp-name maxlength="80" value="${HF.escapeAttr(
                comp.name
              )}" aria-label="Nombre de la composición" spellcheck="false">
              <span class="save-state" data-save-state><span class="status-dot"></span> Guardado</span>
            </div>
          </div>
          <div class="builder-head-actions">
            <button type="button" class="ghost-btn" data-open-window title="Abrir overlay en una ventana">${icon(
              'window'
            )}<span class="btn-text">Ventana</span></button>
            <button type="button" class="gold-btn" data-open-overlay title="Abre el overlay ahora; no espera a la partida">${icon(
              'overlay'
            )}<span class="btn-text">Overlay</span></button>
            <button type="button" class="icon-btn" data-duplicate title="Duplicar composición">${icon(
              'copy'
            )}</button>
            <button type="button" class="icon-btn danger" data-delete title="Eliminar composición">${icon(
              'trash'
            )}</button>
          </div>
        </header>

        <div class="drag-banner" data-drag-banner hidden>
          ${icon('overlay')} Suelta el objeto sobre un campeón del tablero
        </div>

        <div class="builder-layout">
          <aside class="panel synergy-panel">
            <div class="panel-heading">
              <div><span class="eyebrow">TABLERO ACTUAL</span><h2>Sinergias</h2></div>
              <span class="team-count" data-team-count></span>
            </div>
            <div class="synergy-list" data-synergy-list></div>
            <div class="panel-note">Las sinergias se calculan con campeones únicos y emblemas equipados.</div>
          </aside>

          <main class="builder-center">
            <section class="panel stage-panel">
              <div class="stage-top">
                <div class="stage-tabs" data-stage-tabs role="tablist" aria-label="Etapa de juego"></div>
                <div class="stage-tools">
                  <label class="copy-source"><span>Copiar desde</span>
                    <select data-copy-source aria-label="Etapa de origen">
                      ${HF.STAGES.filter((s) => s.id !== initialStage)
                        .map((s) => `<option value="${s.id}">${s.short}</option>`)
                        .join('')}
                    </select>
                  </label>
                  <button type="button" class="ghost-btn small" data-copy-stage>Copiar</button>
                  <button type="button" class="ghost-btn small danger-text" data-clear-stage>Limpiar</button>
                </div>
              </div>
              <div class="stage-sub" data-stage-sub></div>
              <div class="board-frame">
                <div class="board-side-label top">FRENTE</div>
                <div class="hex-board" data-board role="group" aria-label="Tablero de 4 filas por 7 columnas"></div>
                <div class="board-side-label bottom">TU LADO</div>
              </div>
              <div class="stage-foot">
                <span data-stage-summary></span>
                <span class="autosave-hint">${icon('spark')} Se guarda automáticamente en este navegador</span>
              </div>
            </section>

            <section class="panel picker" data-picker>
              <div class="picker-head">
                <div class="picker-title">
                  <span class="eyebrow" data-picker-eyebrow>BANCO DE UNIDADES</span>
                  <h2 data-picker-title>Campeones</h2>
                </div>
                <label class="mode-switch" title="Cambiar entre campeones y objetos">
                  <span class="mode-label">Objetos</span>
                  <span class="switch-ui">
                    <input id="mode-toggle" class="x10l6tqk x1i1rx1s xjm9jq1 x1717udv xb3r6kr xzpqnlu xux1wft x1wty727" type="checkbox" checked>
                    <span class="switch-track"><span class="switch-knob"></span></span>
                  </span>
                  <span class="mode-label">Campeones</span>
                </label>
              </div>
              <div class="picker-mode-hint" data-picker-hint></div>
              <div class="picker-filters" data-picker-filters></div>
              <div class="picker-body" data-picker-body></div>
              <div class="picker-detail" data-picker-detail></div>
            </section>
          </main>

          <aside class="panel inspector" data-inspector></aside>
        </div>
      </div>`;

    const refs = {
      saveState: appEl.querySelector('[data-save-state]'),
      stageTabs: appEl.querySelector('[data-stage-tabs]'),
      stageSub: appEl.querySelector('[data-stage-sub]'),
      board: appEl.querySelector('[data-board]'),
      stageSummary: appEl.querySelector('[data-stage-summary]'),
      synergyList: appEl.querySelector('[data-synergy-list]'),
      teamCount: appEl.querySelector('[data-team-count]'),
      pickerTitle: appEl.querySelector('[data-picker-title]'),
      pickerEyebrow: appEl.querySelector('[data-picker-eyebrow]'),
      pickerHint: appEl.querySelector('[data-picker-hint]'),
      pickerFilters: appEl.querySelector('[data-picker-filters]'),
      pickerBody: appEl.querySelector('[data-picker-body]'),
      pickerDetail: appEl.querySelector('[data-picker-detail]'),
      inspector: appEl.querySelector('[data-inspector]'),
      compName: appEl.querySelector('[data-comp-name]'),
      copySource: appEl.querySelector('[data-copy-source]'),
      dragBanner: appEl.querySelector('[data-drag-banner]')
    };

    function currentStage() {
      return comp.stages[state.stage];
    }

    function selectedUnit() {
      if (state.selectedIndex == null) return null;
      return currentStage().board[state.selectedIndex] || null;
    }

    function markSaving() {
      refs.saveState.classList.add('is-saving');
      refs.saveState.innerHTML = '<span class="status-dot"></span> Guardando…';
      clearTimeout(saveTimer);
      saveTimer = setTimeout(() => {
        refs.saveState.classList.remove('is-saving');
        refs.saveState.classList.add('is-saved');
        refs.saveState.innerHTML = '<span class="status-dot"></span> Guardado';
        clearTimeout(savedFlashTimer);
        savedFlashTimer = setTimeout(() => refs.saveState.classList.remove('is-saved'), 900);
      }, 260);
    }

    function mutate(fn) {
      store.updateComp(comp.id, fn);
      markSaving();
    }

    function setSelected(index) {
      state.selectedIndex = index;
      renderBoard();
      renderInspector();
      renderPickerHint();
      renderPickerDetail();
    }

    function renderHeader() {
      refs.compName.value = comp.name;
      setPageTitle(comp.name);
    }

    function renderStageTabs() {
      refs.stageTabs.innerHTML = HF.STAGES.map((stage) => {
        const count = HF.countFilled(comp.stages[stage.id].board);
        return `<button type="button" role="tab" class="stage-tab ${
          state.stage === stage.id ? 'is-active' : ''
        }" data-stage="${stage.id}" aria-selected="${state.stage === stage.id}">
          <span class="stage-index">${HF.stageIcon(stage.id)}</span>
          <span class="stage-tab-text"><strong>${stage.short}</strong><em>${stage.range}</em></span>
          <span class="stage-count">${count}</span>
        </button>`;
      }).join('');

      const stage = HF.stageById(state.stage);
      refs.stageSub.innerHTML = `<span class="stage-range">${stage.range}</span><span>${stage.hint}</span>`;

      const previousSource = refs.copySource.value;
      const sources = HF.STAGES.filter((entry) => entry.id !== state.stage);
      refs.copySource.innerHTML = sources
        .map(
          (entry) =>
            `<option value="${entry.id}"${
              entry.id === previousSource ? ' selected' : ''
            }>${entry.short}</option>`
        )
        .join('');
      if (!sources.some((entry) => entry.id === previousSource)) {
        refs.copySource.value = sources[0].id;
      }
    }

    function renderBoard() {
      const board = currentStage().board;
      const count = HF.countFilled(board);
      refs.board.innerHTML = board
        .map((unit, index) => {
          if (!unit) {
            return `<div class="board-cell is-empty" tabindex="0" data-index="${index}" aria-label="Casilla ${index + 1}, vacía">
              <span class="hex-shape"><span class="hex-empty-mark">+</span></span>
            </div>`;
          }
          const champ = HF.getChampion(unit.championSlug);
          if (!champ) return '';
          const isSelected = state.selectedIndex === index;
          return `<div class="board-cell has-unit ${HF.costClass(champ.cost)} ${
            isSelected ? 'is-selected' : ''
          }" tabindex="0" draggable="true" data-index="${index}" aria-label="${HF.escapeAttr(
            `${champ.name}, ${unit.star || 2} estrellas`
          )}">
            <span class="hex-shape">
              <span class="hex-image-wrap">${HF.championImg(champ.slug, 'hex-champ-img')}</span>
              <span class="hex-stars">${'★'.repeat(unit.star || 2)}</span>
            </span>
            <span class="hex-cost ${HF.costClass(champ.cost)}">${HF.costLabel(champ.cost)}</span>
            ${
              unit.items && unit.items.length
                ? `<span class="hex-items">${unit.items
                    .slice(0, 3)
                    .map((slug) => {
                      const item = HF.getItem(slug);
                      return item ? HF.itemImg(item.slug, 'hex-item-img', item.name) : '';
                    })
                    .join('')}</span>`
                : ''
            }
            <button type="button" class="cell-remove" data-remove-unit="${index}" aria-label="Quitar ${
              champ.name
            }"><span aria-hidden="true">×</span></button>
          </div>`;
        })
        .join('');

      refs.teamCount.textContent = `${count} ${count === 1 ? 'unidad' : 'unidades'}`;
      refs.teamCount.classList.toggle('is-over', count > 10);
      const stage = HF.stageById(state.stage);
      refs.stageSummary.innerHTML = `<strong>${count}</strong> unidades en ${stage.short.toLowerCase()}${
        count > 10 ? ' · <span class="danger-text">más de 10, revisa el tablero</span>' : ''
      }`;
      renderStageTabs();
    }

    function renderSynergy() {
      const board = currentStage().board;
      const { rows, unitCount, uniqueCount } = HF.computeSynergies(board);
      refs.teamCount.textContent = `${unitCount} ${unitCount === 1 ? 'unidad' : 'unidades'}`;
      refs.teamCount.classList.toggle('is-over', unitCount > 10);
      if (!rows.length) {
        refs.synergyList.innerHTML = `<div class="panel-empty">
          <span class="empty-glyph">◇</span>
          <p>Coloca campeones en el tablero para ver las sinergias activas.</p>
        </div>`;
        return;
      }
      refs.synergyList.innerHTML = rows
        .map((row) => {
          const trait = row.trait;
          const expanded = state.expandedTrait === trait.slug;
          const countLabel =
            trait.countingMode === 'starLevel' ? `${row.count}★` : String(row.count);
          const tier = HF.rowTier(row);
          const tierLabel = HF.tierLabel(tier);
          const breakpoints = row.needed
            .map(
              (needed) =>
                `<span class="breakpoint ${
                  row.count >= needed ? 'is-reached' : ''
                }">${needed}</span>`
            )
            .join('<span class="bp-sep">·</span>');
          const effect = row.activeBonuses.length
            ? row.activeBonuses.map((bonus) => bonus.effect).join(' ')
            : row.next
            ? `Falta ${row.next.needed - row.count} para ${row.next.needed}`
            : '';
          const allBonuses = (trait.bonuses || [])
            .map(
              (bonus) => `<li class="${row.count >= bonus.needed ? 'is-reached' : ''}">
                <span>${bonus.needed}</span><p>${HF.formatText(bonus.effect)}</p>
              </li>`
            )
            .join('');
          return `<div class="syn-item ${row.active ? 'is-active' : 'is-inactive'} ${
            expanded ? 'is-expanded' : ''
          }" data-tier="${tier}">
            <button type="button" class="syn-row" data-synergy="${trait.slug}" aria-expanded="${expanded}">
              <span class="syn-emblem" data-tier="${tier}" aria-hidden="true">
                <img class="syn-icon" src="${HF.traitIcon(trait.slug)}" alt="" loading="lazy">
                <span class="syn-count">${HF.escapeHtml(countLabel)}</span>
              </span>
              <span class="syn-main">
                <span class="syn-title"><strong>${HF.escapeHtml(trait.name)}</strong><em class="syn-tier">${tierLabel}</em></span>
                <span class="syn-breakpoints">${breakpoints}</span>
                <span class="syn-effect">${HF.escapeHtml(effect)}</span>
              </span>
              <span class="syn-chevron">${expanded ? '−' : '+'}</span>
            </button>
            <div class="syn-more" ${expanded ? '' : 'hidden'}>
              <p class="syn-desc">${HF.formatText(trait.description || '')}</p>
              <ul class="syn-bonus-list">${allBonuses}</ul>
            </div>
          </div>`;
        })
        .join('');
    }

    function renderInspector() {
      const unit = selectedUnit();
      const stage = currentStage();
      if (!unit) {
        refs.inspector.innerHTML = `
          <div class="panel-heading inspector-heading">
            <div><span class="eyebrow">DETALLE</span><h2>Tu plan</h2></div>
            <span class="panel-kicker">${HF.stageById(state.stage).tag}</span>
          </div>
          <div class="inspector-empty">
            <div class="inspector-hint-card">
              <span class="hint-icon">${icon('spark')}</span>
              <h3>Selecciona un campeón</h3>
              <p>Haz clic en una unidad del tablero para configurar estrellas, items y notas.</p>
            </div>
            <label class="field-block">
              <span>Notas de la etapa</span>
              <textarea data-stage-notes maxlength="2000" rows="5" placeholder="Ej. Prioriza subir a nivel 8, guarda 50 de oro…">${HF.escapeHtml(
                stage.notes || ''
              )}</textarea>
            </label>
            <label class="field-block">
              <span>Notas generales</span>
              <textarea data-comp-notes maxlength="2000" rows="3" placeholder="Plan de la composición, augments, posicionamiento…">${HF.escapeHtml(
                comp.notes || ''
              )}</textarea>
            </label>
            <div class="shortcut-card">
              <span class="eyebrow">ATAJOS</span>
              <ul>
                <li><kbd>1</kbd><kbd>2</kbd><kbd>3</kbd><span>Cambiar etapa</span></li>
                <li><kbd>Supr</kbd><span>Quitar campeón seleccionado</span></li>
                <li><kbd>Esc</kbd><span>Cerrar selección</span></li>
              </ul>
            </div>
            <button type="button" class="gold-btn full" data-open-overlay-inspector>${icon('overlay')} Abrir overlay durante la partida</button>
          </div>`;
        return;
      }

      const champ = HF.getChampion(unit.championSlug);
      if (!champ) {
        refs.inspector.innerHTML = '';
        return;
      }
      const items = (unit.items || []).map(HF.getItem).filter(Boolean);
      const recommended = (champ.recommended || []).map(HF.getItem).filter(Boolean);
      const traits = HF.championTraits(champ);
      refs.inspector.innerHTML = `
        <div class="inspector-unit-head">
          <div class="inspector-portrait ${HF.costClass(champ.cost)}">
            ${HF.championImg(champ.slug, 'inspector-img')}
            <span class="portrait-cost ${HF.costClass(champ.cost)}">${HF.costLabel(champ.cost)}</span>
          </div>
          <div class="inspector-unit-title">
            <span class="eyebrow">${champ.cost}g · ${HF.traitTypeLabel(
        traits[0] ? traits[0].type : 'class'
      )}</span>
            <h2>${HF.escapeHtml(champ.name)}</h2>
            <div class="unit-traits">${traitPills(champ, true)}</div>
          </div>
          <button type="button" class="icon-btn danger" data-remove-selected title="Quitar del tablero">${icon(
            'trash'
          )}</button>
        </div>

        <div class="inspector-section">
          <div class="section-label"><span>Estrellas</span><em>${'★'.repeat(unit.star || 2)}</em></div>
          <div class="star-control" role="group" aria-label="Estrellas">
            ${[1, 2, 3]
              .map(
                (star) =>
                  `<button type="button" class="star-btn ${
                    (unit.star || 2) === star ? 'is-active' : ''
                  }" data-star="${star}" aria-pressed="${(unit.star || 2) === star}">${'★'.repeat(
                    star
                  )}</button>`
              )
              .join('')}
          </div>
        </div>

        <div class="inspector-section">
          <div class="section-label"><span>Items</span><em>${items.length}/3</em></div>
          <div class="item-slots">
            ${[0, 1, 2]
              .map((slot) =>
                items[slot]
                  ? `<button type="button" class="item-slot is-filled" data-slot="${slot}" title="Quitar ${
                      items[slot].name
                    }">
                      <span class="slot-img-wrap">${HF.itemImg(
                        items[slot].slug,
                        'slot-img',
                        items[slot].name
                      )}</span>
                      <span class="slot-info">
                        <span class="slot-name">${HF.escapeHtml(items[slot].name)}</span>
                        <span class="slot-cat">${HF.itemCategoryShort(items[slot].category)}</span>
                      </span>
                      <span class="slot-remove" aria-hidden="true">×</span>
                    </button>`
                  : `<button type="button" class="item-slot is-empty" data-add-item title="Añadir objeto">
                      <span class="slot-empty-plus">${icon('plus')}</span>
                      <span class="slot-info">
                        <span class="slot-name">Añadir objeto</span>
                        <span class="slot-cat">Ranura libre</span>
                      </span>
                    </button>`
              )
              .join('')}
          </div>
          <button type="button" class="ghost-btn full small" data-add-item>${icon('plus')} Elegir item del banco</button>
        </div>

        <div class="inspector-section">
          <div class="section-label"><span>Recomendados</span><em>Genéricos</em></div>
          <div class="recommended-list">
            ${
              recommended.length
                ? recommended
                    .map((item) => {
                      const equipped = items.some((entry) => entry.slug === item.slug);
                      return `<button type="button" class="recommended-item ${
                        equipped ? 'is-equipped' : ''
                      }" data-rec-item="${item.slug}" title="${HF.escapeAttr(
                        item.description || item.name
                      )}">
                        ${HF.itemImg(item.slug, 'rec-img', item.name)}
                        <span>${HF.escapeHtml(item.name)}</span>
                        <em>${equipped ? 'Equipado' : '+'}</em>
                      </button>`;
                    })
                    .join('')
                : '<span class="muted-small">Sin recomendaciones para este campeón.</span>'
            }
          </div>
          <p class="small-help">Si no defines items, el overlay mostrará estos como respaldo.</p>
        </div>

        <div class="inspector-section">
          <label class="field-block">
            <span>Nota del campeón</span>
            <textarea data-unit-note maxlength="500" rows="2" placeholder="Ej. No gastar oro hasta 4-1…">${HF.escapeHtml(
              unit.note || ''
            )}</textarea>
          </label>
        </div>

        <div class="inspector-section inspector-traits">
          ${traits
            .map(
              (trait) => `<div class="trait-detail">
                <span class="trait-detail-badge ${trait.type === 'class' ? 'is-class' : 'is-origin'}">
                  <img class="trait-detail-icon" src="${HF.traitIcon(trait.slug)}" alt="">
                </span>
                <div><strong>${HF.escapeHtml(trait.name)}</strong><p>${HF.formatText(
                  trait.description || ''
                )}</p></div>
              </div>`
            )
            .join('')}
        </div>

        <button type="button" class="ghost-btn full danger-text" data-remove-selected>${icon(
          'trash'
        )} Quitar del tablero</button>
      `;
    }

    function renderFilters() {
      if (state.mode === 'champions') {
        refs.pickerTitle.textContent = 'Campeones';
        const costs = [...new Set(HF.champions.map((champ) => champ.cost))].sort((a, b) => a - b);
        const traitOptions = HF.traits
          .slice()
          .sort((a, b) => a.name.localeCompare(b.name))
          .map(
            (trait) =>
              `<option value="${trait.slug}"${
                state.champTrait === trait.slug ? ' selected' : ''
              }>${HF.escapeHtml(trait.name)}</option>`
          )
          .join('');
        refs.pickerFilters.innerHTML = `
          <div class="picker-search-row">
            <label class="search-field compact">${icon('search')}
              <input type="search" data-champ-search placeholder="Buscar campeón o sinergia…" value="${HF.escapeAttr(
                state.champSearch
              )}" autocomplete="off">
            </label>
            <label class="select-field compact"><span>Sinergia</span>
              <select data-champ-trait><option value="all">Todas</option>${traitOptions}</select>
            </label>
            <label class="select-field compact"><span>Orden</span>
              <select data-champ-sort>
                <option value="cost"${state.champSort === 'cost' ? ' selected' : ''}>Coste</option>
                <option value="name"${state.champSort === 'name' ? ' selected' : ''}>A-Z</option>
                <option value="costDesc"${
                  state.champSort === 'costDesc' ? ' selected' : ''
                }>Coste alto</option>
              </select>
            </label>
          </div>
          <div class="cost-filter" role="group" aria-label="Filtrar por coste">
            <button type="button" class="cost-chip ${
              state.champCost === 'all' ? 'is-active' : ''
            }" data-cost="all">Todos</button>
            ${costs
              .map(
                (cost) =>
                  `<button type="button" class="cost-chip ${HF.costClass(cost)} ${
                    state.champCost === String(cost) ? 'is-active' : ''
                  }" data-cost="${cost}">${cost}g</button>`
              )
              .join('')}
          </div>`;
      } else {
        refs.pickerTitle.textContent = 'Objetos';
        refs.pickerFilters.innerHTML = `
          <div class="picker-search-row">
            <label class="search-field compact">${icon('search')}
              <input type="search" data-item-search placeholder="Buscar objeto…" value="${HF.escapeAttr(
                state.itemSearch
              )}" autocomplete="off">
            </label>
          </div>
          <div class="category-tabs" role="tablist" aria-label="Categoría de objetos">
            ${[
              ['completed', 'Completos'],
              ['component', 'Componentes'],
              ['emblem', 'Emblemas'],
              ['artifact', 'Artefactos']
            ]
              .map(
                ([id, label]) =>
                  `<button type="button" class="category-tab ${
                    state.itemCategory === id ? 'is-active' : ''
                  }" data-item-category="${id}" role="tab" aria-selected="${
                    state.itemCategory === id
                  }">${label}</button>`
              )
              .join('')}
          </div>`;
      }
    }

    function championCards() {
      const query = state.champSearch.trim().toLowerCase();
      let champs = HF.champions.filter((champ) => {
        if (state.champCost !== 'all' && String(champ.cost) !== state.champCost) return false;
        if (state.champTrait !== 'all' && !(champ.traits || []).includes(state.champTrait)) return false;
        if (!query) return true;
        const traits = HF.championTraits(champ).map((trait) => trait.name.toLowerCase());
        return champ.name.toLowerCase().includes(query) || traits.some((name) => name.includes(query));
      });
      if (state.champSort === 'name') champs.sort((a, b) => a.name.localeCompare(b.name));
      else if (state.champSort === 'costDesc')
        champs.sort((a, b) => b.cost - a.cost || a.name.localeCompare(b.name));
      else champs.sort((a, b) => a.cost - b.cost || a.name.localeCompare(b.name));

      const card = (champ) => `<div class="champ-card ${HF.costClass(
        champ.cost
      )} ${state.selectedChampion === champ.slug ? 'is-selected' : ''}" role="button" tabindex="0" aria-label="${HF.escapeAttr(
        championLabel(champ)
      )}" data-champ="${champ.slug}" draggable="true" title="${HF.escapeAttr(
        championLabel(champ)
      )}">
        ${HF.championImg(champ.slug, 'champ-card-img')}
        <span class="champ-cost ${HF.costClass(champ.cost)}">${HF.costLabel(champ.cost)}</span>
        ${champ.unlock ? `<span class="champ-lock" title="Requiere desbloqueo">🔒</span>` : ''}
        <span class="champ-card-name">${HF.escapeHtml(champ.name)}</span>
        <span class="champ-card-traits">${HF.championTraits(champ)
          .map((trait) => HF.escapeHtml(trait.name))
          .join(' · ')}</span>
      </div>`;

      if (state.champSort === 'cost') {
        const groups = new Map();
        for (const champ of champs) {
          if (!groups.has(champ.cost)) groups.set(champ.cost, []);
          groups.get(champ.cost).push(champ);
        }
        return [...groups.entries()]
          .map(
            ([cost, list]) => `<div class="champ-group">
              <div class="champ-group-head"><span class="cost-dot ${HF.costClass(
                cost
              )}"></span><strong>${cost}g</strong><em>${list.length}</em></div>
              <div class="champ-grid">${list.map(card).join('')}</div>
            </div>`
          )
          .join('');
      }
      return `<div class="champ-grid">${champs.map(card).join('')}</div>`;
    }

    function itemCards() {
      const query = state.itemSearch.trim().toLowerCase();
      const items = HF.items.filter((item) => {
        if (item.category !== state.itemCategory) return false;
        if (!query) return true;
        return (
          item.name.toLowerCase().includes(query) ||
          (item.buildsFrom || []).some((slug) => (HF.getItem(slug) || {}).name?.toLowerCase().includes(query))
        );
      });
      if (!items.length) {
        return `<div class="picker-empty">No hay objetos con ese filtro.</div>`;
      }
      return `<div class="item-grid">${items
        .map(
          (item) => `<div class="item-card ${
            state.selectedItem === item.slug ? 'is-selected' : ''
          }" role="button" tabindex="0" aria-label="${HF.escapeAttr(
            item.name
          )}" data-item="${item.slug}" draggable="true" title="${HF.escapeAttr(item.name)}">
            ${HF.itemImg(item.slug, 'item-card-img', item.name)}
            <span class="item-card-name">${HF.escapeHtml(item.name)}</span>
            <span class="item-card-cat">${HF.itemCategoryShort(item.category)}</span>
          </div>`
        )
        .join('')}</div>`;
    }

    function renderPickerBody() {
      refs.pickerBody.innerHTML = state.mode === 'champions' ? championCards() : itemCards();
      renderPickerDetail();
    }

    function renderPickerDetail() {
      if (state.mode === 'champions') {
        if (!state.selectedChampion) {
          const cost = state.champCost === 'all' ? 'todos los costes' : `${state.champCost}g`;
          refs.pickerDetail.innerHTML = `<div class="picker-tip"><span class="tip-orb">${icon(
            'search'
          )}</span><div><strong>Elige un campeón</strong><p>${HF.champions.length} unidades · ${cost} · Haz clic en una casilla vacía del tablero o arrástralo.</p></div></div>`;
          return;
        }
        const champ = HF.getChampion(state.selectedChampion);
        if (!champ) return;
        refs.pickerDetail.innerHTML = `<div class="picker-selection ${HF.costClass(champ.cost)}">
          <span class="selection-portrait ${HF.costClass(champ.cost)}">${HF.championImg(
            champ.slug,
            'selection-img'
          )}</span>
          <div class="selection-main">
            <div class="selection-title"><strong>${HF.escapeHtml(champ.name)}</strong><span class="cost-badge ${HF.costClass(
            champ.cost
          )}">${champ.cost}g</span></div>
            <div class="unit-traits">${traitPills(champ, true)}</div>
            <div class="selection-items">${(champ.recommended || [])
              .map((slug) => HF.getItem(slug))
              .filter(Boolean)
              .map((item) => HF.itemImg(item.slug, 'selection-item-img', item.name))
              .join('')}<span>Recomendados</span></div>
          </div>
          <div class="selection-actions">
            <button type="button" class="gold-btn small" data-place-first>Colocar</button>
            <button type="button" class="ghost-btn small" data-cancel-pick>Cancelar</button>
          </div>
        </div>`;
        return;
      }

      if (!state.selectedItem) {
        refs.pickerDetail.innerHTML = `<div class="picker-tip"><span class="tip-orb">${icon(
          'spark'
        )}</span><div><strong>Elige un objeto</strong><p>Después haz clic en un campeón del tablero para equiparlo. También puedes arrastrarlo.</p></div></div>`;
        return;
      }
      const item = HF.getItem(state.selectedItem);
      if (!item) return;
      const from = (item.buildsFrom || []).map(HF.getItem).filter(Boolean);
      const targetUnit = state.selectedIndex != null ? currentStage().board[state.selectedIndex] : null;
      const targetChamp = targetUnit ? HF.getChampion(targetUnit.championSlug) : null;
      refs.pickerDetail.innerHTML = `<div class="picker-selection is-item">
        <span class="selection-item">${HF.itemImg(item.slug, 'selection-item-big', item.name)}</span>
        <div class="selection-main">
          <div class="selection-title"><strong>${HF.escapeHtml(item.name)}</strong><span class="cost-badge">${HF.itemCategoryShort(
            item.category
          )}</span></div>
          <p class="item-desc">${HF.formatText(item.description || '')}</p>
          ${
            from.length
              ? `<div class="builds-from"><span>Se construye con</span>${from
                  .map((part) => HF.itemImg(part.slug, 'build-part', part.name))
                  .join('')}</div>`
              : ''
          }
        </div>
        <div class="selection-actions">
          ${
            targetChamp
              ? `<button type="button" class="gold-btn small" data-equip-selected>Equipar a ${HF.escapeHtml(
                  targetChamp.name
                )}</button>`
              : ''
          }
          <button type="button" class="ghost-btn small" data-cancel-item>Cancelar</button>
        </div>
      </div>`;
    }

    function renderPickerHint() {
      const targetUnit = state.selectedIndex != null ? currentStage().board[state.selectedIndex] : null;
      const targetChamp = targetUnit ? HF.getChampion(targetUnit.championSlug) : null;
      refs.pickerHint.innerHTML =
        state.mode === 'champions'
          ? '<span class="hint-dot"></span> Haz clic en un campeón y luego en una casilla. También puedes arrastrarlo al tablero.'
          : `<span class="hint-dot"></span> Selecciona un objeto y haz clic en un campeón, o arrástralo al tablero.${
              targetChamp ? ` <strong>Objetivo: ${HF.escapeHtml(targetChamp.name)}</strong>` : ''
            }`;
    }

    function renderPicker() {
      const toggle = appEl.querySelector('#mode-toggle');
      if (toggle) toggle.checked = state.mode === 'champions';
      refs.pickerEyebrow.textContent =
        state.mode === 'champions' ? 'BANCO DE UNIDADES' : 'BANCO DE OBJETOS';
      renderPickerHint();
      renderFilters();
      renderPickerBody();
    }

    function placeChampion(slug, index) {
      const champ = HF.getChampion(slug);
      if (!champ || index == null || index < 0) return;
      const board = currentStage().board;
      const unit = {
        championSlug: slug,
        star: state.stage === 'early' ? 1 : 2,
        items: [],
        note: ''
      };
      mutate(() => {
        board[index] = unit;
      });
      state.selectedChampion = null;
      state.selectedIndex = index;
      renderBoard();
      renderSynergy();
      renderInspector();
      renderPickerBody();
      HF.toast(`${champ.name} colocado.`);
    }

    function moveUnit(from, to) {
      if (from === to) return;
      const board = currentStage().board;
      if (!board[from]) return;
      const moving = board[from];
      const target = board[to] || null;
      mutate(() => {
        board[to] = moving;
        board[from] = target;
      });
      state.selectedIndex = to;
      renderBoard();
      renderSynergy();
      renderInspector();
    }

    function equipItem(index, itemSlug) {
      const board = currentStage().board;
      const unit = board[index];
      const item = HF.getItem(itemSlug);
      if (!unit || !item) {
        HF.toast('Elige un campeón en el tablero para equipar el objeto.', 'error');
        return;
      }
      if ((unit.items || []).length >= 3) {
        HF.toast('Ese campeón ya tiene 3 objetos.', 'error');
        return;
      }
      if ((unit.items || []).includes(itemSlug)) {
        HF.toast('Ese campeón ya tiene ese objeto.', 'error');
        return;
      }
      mutate(() => {
        unit.items = [...(unit.items || []), itemSlug];
      });
      state.selectedIndex = index;
      renderBoard();
      renderSynergy();
      renderInspector();
      renderPickerHint();
      renderPickerDetail();
      HF.toast(`${item.name} equipado.`);
    }

    function removeUnit(index) {
      const board = currentStage().board;
      const unit = board[index];
      if (!unit) return;
      const champ = HF.getChampion(unit.championSlug);
      mutate(() => {
        board[index] = null;
      });
      if (state.selectedIndex === index) state.selectedIndex = null;
      renderBoard();
      renderSynergy();
      renderInspector();
      renderPickerHint();
      renderPickerDetail();
      HF.toast(`${champ ? champ.name : 'Campeón'} eliminado.`);
    }

    function removeSelected() {
      if (state.selectedIndex == null) return;
      removeUnit(state.selectedIndex);
    }

    function setStar(star) {
      const unit = selectedUnit();
      if (!unit) return;
      mutate(() => {
        unit.star = star;
      });
      renderBoard();
      renderInspector();
    }

    function handleCellClick(index) {
      const board = currentStage().board;
      const unit = board[index];
      if (state.mode === 'items' && state.selectedItem) {
        if (unit) equipItem(index, state.selectedItem);
        else HF.toast('Esa casilla está vacía.', 'error');
        return;
      }
      if (state.selectedChampion) {
        if (!unit) placeChampion(state.selectedChampion, index);
        else {
          state.selectedChampion = null;
          state.selectedItem = null;
          setSelected(index);
          renderPickerBody();
        }
        return;
      }
      if (unit) {
        setSelected(index);
      } else {
        state.selectedIndex = null;
        renderBoard();
        renderInspector();
        renderPickerHint();
        renderPickerDetail();
      }
    }

    function addItemMode() {
      state.mode = 'items';
      state.selectedItem = null;
      state.selectedChampion = null;
      renderPicker();
      document.querySelector('[data-picker]').scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      const search = appEl.querySelector('[data-item-search]');
      if (search) search.focus();
    }

    /* Board events */
    refs.board.addEventListener('click', (event) => {
      const remove = event.target.closest('[data-remove-unit]');
      if (remove) {
        event.stopPropagation();
        removeUnit(Number(remove.dataset.removeUnit));
        return;
      }
      const cell = event.target.closest('[data-index]');
      if (!cell) return;
      handleCellClick(Number(cell.dataset.index));
    });

    refs.board.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' || event.key === ' ') {
        const cell = event.target.closest('[data-index]');
        if (cell) {
          event.preventDefault();
          handleCellClick(Number(cell.dataset.index));
        }
      }
      if (event.key === 'Delete' || event.key === 'Backspace') {
        const cell = event.target.closest('[data-index]');
        if (cell) {
          event.preventDefault();
          removeUnit(Number(cell.dataset.index));
        }
      }
    });

    refs.board.addEventListener('dragstart', (event) => {
      const cell = event.target.closest('.board-cell.has-unit');
      if (!cell) return;
      dragKind = 'unit';
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('application/x-hexforge-unit', cell.dataset.index);
      event.dataTransfer.setData('text/plain', `unit:${cell.dataset.index}`);
      cell.classList.add('is-dragging');
    });
    refs.board.addEventListener('dragend', (event) => {
      dragKind = null;
      const cell = event.target.closest('.board-cell');
      if (cell) cell.classList.remove('is-dragging');
    });
    refs.board.addEventListener('dragover', (event) => {
      const cell = event.target.closest('[data-index]');
      if (!cell) return;
      event.preventDefault();
      event.dataTransfer.dropEffect = dragKind === 'unit' ? 'move' : 'copy';
      cell.classList.add('is-drag-over');
    });
    refs.board.addEventListener('dragleave', (event) => {
      const cell = event.target.closest('[data-index]');
      if (cell) cell.classList.remove('is-drag-over');
    });
    refs.board.addEventListener('drop', (event) => {
      const cell = event.target.closest('[data-index]');
      if (!cell) return;
      event.preventDefault();
      cell.classList.remove('is-drag-over');
      const index = Number(cell.dataset.index);
      setDragUi(null);
      dragKind = null;
      const unitFrom = event.dataTransfer.getData('application/x-hexforge-unit');
      const champ = event.dataTransfer.getData('application/x-hexforge-champion');
      const item = event.dataTransfer.getData('application/x-hexforge-item');
      if (unitFrom !== '') moveUnit(Number(unitFrom), index);
      else if (champ) {
        if (currentStage().board[index]) {
          HF.toast('Esa casilla ya está ocupada.', 'error');
        } else {
          placeChampion(champ, index);
        }
      } else if (item) equipItem(index, item);
    });

    /* Stage tabs */
    refs.stageTabs.addEventListener('click', (event) => {
      const tab = event.target.closest('[data-stage]');
      if (!tab || tab.dataset.stage === state.stage) return;
      state.stage = tab.dataset.stage;
      state.selectedIndex = null;
      state.expandedTrait = null;
      renderStageTabs();
      renderBoard();
      renderSynergy();
      renderInspector();
      renderPicker();
    });

    appEl.querySelector('[data-copy-stage]').addEventListener('click', async () => {
      const from = refs.copySource.value;
      if (from === state.stage) {
        HF.toast('Elige una etapa distinta.', 'error');
        return;
      }
      const source = comp.stages[from];
      const target = currentStage();
      if (HF.countFilled(target.board) > 0) {
        const ok = await confirmDialog(
          'Reemplazar etapa',
          `La etapa ${HF.stageById(state.stage).short.toLowerCase()} ya tiene unidades. Se reemplazará por el tablero de ${HF.stageById(
            from
          ).short.toLowerCase()}.`,
          'Reemplazar',
          true
        );
        if (!ok) return;
      }
      mutate(() => {
        target.board = HF.copyBoard(source.board);
        target.notes = source.notes;
      });
      state.selectedIndex = null;
      renderBoard();
      renderSynergy();
      renderInspector();
      HF.toast('Etapa copiada.');
    });

    appEl.querySelector('[data-clear-stage]').addEventListener('click', async () => {
      const count = HF.countFilled(currentStage().board);
      if (!count) return;
      const ok = await confirmDialog(
        'Limpiar etapa',
        `Se quitarán ${count} unidades de la etapa ${HF.stageById(state.stage).short.toLowerCase()}.`,
        'Limpiar',
        true
      );
      if (!ok) return;
      mutate(() => {
        currentStage().board = new Array(HF.BOARD_SIZE).fill(null);
      });
      state.selectedIndex = null;
      renderBoard();
      renderSynergy();
      renderInspector();
      HF.toast('Etapa limpia.');
    });

    /* Synergy expand */
    refs.synergyList.addEventListener('click', (event) => {
      const button = event.target.closest('[data-synergy]');
      if (!button) return;
      const slug = button.dataset.synergy;
      state.expandedTrait = state.expandedTrait === slug ? null : slug;
      renderSynergy();
    });

    function setDragUi(kind) {
      document.body.classList.toggle('is-dragging-item', kind === 'item');
      document.body.classList.toggle('is-dragging-champion', kind === 'champion');
      refs.dragBanner.hidden = !kind;
      if (kind === 'item') {
        refs.dragBanner.innerHTML = `${icon(
          'overlay'
        )} Suelta el objeto sobre un campeón del tablero`;
      } else if (kind === 'champion') {
        refs.dragBanner.innerHTML = `${icon(
          'overlay'
        )} Suelta el campeón en una casilla libre del tablero`;
      }
    }

    /* Picker events */
    const modeToggle = appEl.querySelector('#mode-toggle');
    modeToggle.addEventListener('change', () => {
      state.mode = modeToggle.checked ? 'champions' : 'items';
      state.selectedChampion = null;
      state.selectedItem = null;
      setDragUi(null);
      renderPicker();
    });

    refs.pickerFilters.addEventListener('input', (event) => {
      if (event.target.matches('[data-champ-search]')) {
        state.champSearch = event.target.value;
        renderPickerBody();
      }
      if (event.target.matches('[data-item-search]')) {
        state.itemSearch = event.target.value;
        renderPickerBody();
      }
    });

    refs.pickerFilters.addEventListener('change', (event) => {
      if (event.target.matches('[data-champ-trait]')) {
        state.champTrait = event.target.value;
        renderPickerBody();
      }
      if (event.target.matches('[data-champ-sort]')) {
        state.champSort = event.target.value;
        renderPickerBody();
      }
    });

    refs.pickerFilters.addEventListener('click', (event) => {
      const cost = event.target.closest('[data-cost]');
      if (cost) {
        state.champCost = cost.dataset.cost;
        refs.pickerFilters.querySelectorAll('[data-cost]').forEach((button) => {
          button.classList.toggle('is-active', button === cost);
        });
        renderPickerBody();
        return;
      }
      const category = event.target.closest('[data-item-category]');
      if (category) {
        state.itemCategory = category.dataset.itemCategory;
        refs.pickerFilters.querySelectorAll('[data-item-category]').forEach((button) => {
          const active = button === category;
          button.classList.toggle('is-active', active);
          button.setAttribute('aria-selected', String(active));
        });
        renderPickerBody();
      }
    });

    refs.pickerBody.addEventListener('click', (event) => {
      const champ = event.target.closest('[data-champ]');
      if (champ) {
        state.selectedChampion = champ.dataset.champ;
        state.selectedItem = null;
        refs.pickerBody.querySelectorAll('[data-champ]').forEach((button) => {
          button.classList.toggle('is-selected', button === champ);
        });
        renderPickerDetail();
        return;
      }
      const item = event.target.closest('[data-item]');
      if (item) {
        state.selectedItem = item.dataset.item;
        state.selectedChampion = null;
        refs.pickerBody.querySelectorAll('[data-item]').forEach((button) => {
          button.classList.toggle('is-selected', button === item);
        });
        renderPickerDetail();
      }
    });

    refs.pickerBody.addEventListener('dblclick', (event) => {
      const champ = event.target.closest('[data-champ]');
      if (!champ) return;
      const index = HF.firstEmptyIndex(currentStage().board);
      if (index < 0) {
        HF.toast('El tablero está lleno.', 'error');
        return;
      }
      state.selectedChampion = champ.dataset.champ;
      placeChampion(champ.dataset.champ, index);
    });

    refs.pickerBody.addEventListener('keydown', (event) => {
      if (event.key !== 'Enter' && event.key !== ' ') return;
      const card = event.target.closest('[data-champ], [data-item]');
      if (!card) return;
      event.preventDefault();
      card.click();
    });

    refs.pickerBody.addEventListener('dragstart', (event) => {
      const champ = event.target.closest('[data-champ]');
      const item = event.target.closest('[data-item]');
      if (champ) {
        dragKind = 'champion';
        event.dataTransfer.effectAllowed = 'copy';
        event.dataTransfer.setData('application/x-hexforge-champion', champ.dataset.champ);
        event.dataTransfer.setData('text/plain', `champion:${champ.dataset.champ}`);
        setDragUi('champion');
      }
      if (item) {
        dragKind = 'item';
        event.dataTransfer.effectAllowed = 'copy';
        event.dataTransfer.setData('application/x-hexforge-item', item.dataset.item);
        event.dataTransfer.setData('text/plain', `item:${item.dataset.item}`);
        setDragUi('item');
      }
    });

    refs.pickerBody.addEventListener('dragend', () => {
      dragKind = null;
      setDragUi(null);
    });

    refs.pickerDetail.addEventListener('click', (event) => {
      if (event.target.closest('[data-equip-selected]')) {
        if (state.selectedItem == null || state.selectedIndex == null) return;
        equipItem(state.selectedIndex, state.selectedItem);
        return;
      }
      if (event.target.closest('[data-place-first]')) {
        if (!state.selectedChampion) return;
        const index = HF.firstEmptyIndex(currentStage().board);
        if (index < 0) {
          HF.toast('El tablero está lleno.', 'error');
          return;
        }
        placeChampion(state.selectedChampion, index);
      }
      if (event.target.closest('[data-cancel-pick]')) {
        state.selectedChampion = null;
        refs.pickerBody.querySelectorAll('[data-champ]').forEach((button) =>
          button.classList.remove('is-selected')
        );
        renderPickerDetail();
      }
      if (event.target.closest('[data-cancel-item]')) {
        state.selectedItem = null;
        refs.pickerBody.querySelectorAll('[data-item]').forEach((button) =>
          button.classList.remove('is-selected')
        );
        renderPickerDetail();
      }
    });

    /* Inspector events */
    refs.inspector.addEventListener('click', (event) => {
      if (event.target.closest('[data-open-overlay-inspector]')) {
        openOverlayFromBuilder();
        return;
      }
      const star = event.target.closest('[data-star]');
      if (star) {
        setStar(Number(star.dataset.star));
        return;
      }
      const addItem = event.target.closest('[data-add-item]');
      if (addItem) {
        addItemMode();
        return;
      }
      const slot = event.target.closest('[data-slot]');
      if (slot) {
        const unit = selectedUnit();
        if (!unit) return;
        const slotIndex = Number(slot.dataset.slot);
        mutate(() => {
          unit.items.splice(slotIndex, 1);
        });
        renderBoard();
        renderInspector();
        HF.toast('Objeto quitado.');
        return;
      }
      const rec = event.target.closest('[data-rec-item]');
      if (rec) {
        equipItem(state.selectedIndex, rec.dataset.recItem);
        return;
      }
      if (event.target.closest('[data-remove-selected]')) {
        removeSelected();
      }
    });

    refs.inspector.addEventListener('input', (event) => {
      if (event.target.matches('[data-stage-notes]')) {
        currentStage().notes = event.target.value;
        pendingNoteSave = true;
        clearTimeout(noteTimer);
        noteTimer = setTimeout(() => {
          pendingNoteSave = false;
          markSaving();
          store.touchComp(comp.id);
        }, 450);
      }
      if (event.target.matches('[data-comp-notes]')) {
        comp.notes = event.target.value;
        pendingNoteSave = true;
        clearTimeout(noteTimer);
        noteTimer = setTimeout(() => {
          pendingNoteSave = false;
          markSaving();
          store.touchComp(comp.id);
        }, 450);
      }
      if (event.target.matches('[data-unit-note]')) {
        const unit = selectedUnit();
        if (!unit) return;
        unit.note = event.target.value.slice(0, 500);
        pendingNoteSave = true;
        clearTimeout(noteTimer);
        noteTimer = setTimeout(() => {
          pendingNoteSave = false;
          markSaving();
          store.touchComp(comp.id);
        }, 450);
      }
    });

    /* Header events */
    refs.compName.addEventListener('input', () => {
      comp.name = refs.compName.value.slice(0, 80) || 'Sin título';
      pendingNoteSave = true;
      setPageTitle(comp.name);
      clearTimeout(noteTimer);
      noteTimer = setTimeout(() => {
        pendingNoteSave = false;
        markSaving();
        store.touchComp(comp.id);
      }, 450);
    });
    refs.compName.addEventListener('blur', () => {
      if (!refs.compName.value.trim()) {
        comp.name = 'Sin título';
        refs.compName.value = comp.name;
      }
      pendingNoteSave = false;
      setPageTitle(comp.name);
      store.touchComp(comp.id);
    });

    async function openOverlayFromBuilder() {
      await HF.overlay.launch(comp.id);
    }

    appEl.querySelectorAll('[data-open-overlay]').forEach((button) => {
      button.addEventListener('click', openOverlayFromBuilder);
    });
    appEl.querySelector('[data-open-window]').addEventListener('click', () => {
      const win = HF.overlay.openOverlayWindow(comp.id);
      if (!win) HF.overlay.showFallbackDialog(comp.id);
    });
    appEl.querySelector('[data-duplicate]').addEventListener('click', () => {
      const copy = store.duplicateComp(comp.id);
      if (copy) {
        HF.toast('Composición duplicada.');
        location.hash = `#/builder/${copy.id}`;
      }
    });
    appEl.querySelector('[data-delete]').addEventListener('click', async () => {
      const ok = await confirmDialog(
        'Eliminar composición',
        `Se eliminará “${comp.name}” y sus tres etapas. Esta acción no se puede deshacer.`,
        'Eliminar',
        true
      );
      if (!ok) return;
      store.deleteComp(comp.id);
      HF.toast('Composición eliminada.');
      location.hash = '#/';
    });

    /* Global keyboard shortcuts */
    function onKeydown(event) {
      const tag = (event.target && event.target.tagName) || '';
      const typing = /INPUT|TEXTAREA|SELECT/.test(tag) || event.target.isContentEditable;
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
        event.preventDefault();
        store.touchComp(comp.id);
        markSaving();
        HF.toast('Composición guardada.');
        return;
      }
      if (typing) return;
      if (event.key === 'Escape') {
        state.selectedIndex = null;
        state.selectedChampion = null;
        state.selectedItem = null;
        renderBoard();
        renderInspector();
        renderPickerBody();
      }
      if (event.key === 'Delete' || event.key === 'Backspace') {
        if (state.selectedIndex != null) {
          event.preventDefault();
          removeSelected();
        }
      }
      if (['1', '2', '3'].includes(event.key)) {
        const stage = HF.STAGES[Number(event.key) - 1];
        if (stage && stage.id !== state.stage) {
          state.stage = stage.id;
          state.selectedIndex = null;
          renderStageTabs();
          renderBoard();
          renderSynergy();
          renderInspector();
          renderPicker();
        }
      }
    }
    document.addEventListener('keydown', onKeydown);

    renderHeader();
    renderStageTabs();
    renderBoard();
    renderSynergy();
    renderInspector();
    renderPicker();

    return {
      destroy() {
        if (pendingNoteSave) store.touchComp(comp.id);
        clearTimeout(saveTimer);
        clearTimeout(noteTimer);
        clearTimeout(savedFlashTimer);
        document.removeEventListener('keydown', onKeydown);
        appEl.innerHTML = '';
      }
    };
  }

  function hexLogo() {
    return `<svg viewBox="0 0 64 64" aria-hidden="true">
      <path d="M32 2 58 17v30L32 62 6 47V17Z" fill="none" stroke="currentColor" stroke-width="2.5"/>
      <path d="M22 18h7v10h6V18h7v28h-7V34h-6v12h-7Z" fill="currentColor"/>
    </svg>`;
  }

  /* ------------------------------------------------------------------ */
  /* Router                                                              */
  /* ------------------------------------------------------------------ */

  let currentView = null;

  function parseRoute() {
    const raw = location.hash.replace(/^#\/?/, '');
    const [pathPart, queryPart] = raw.split('?');
    const parts = pathPart.split('/').filter(Boolean);
    const params = new URLSearchParams(queryPart || '');
    if (parts[0] === 'builder' && parts[1]) {
      return { name: 'builder', id: decodeURIComponent(parts[1]) };
    }
    if (parts[0] === 'overlay') {
      return {
        name: 'overlay',
        id: parts[1] ? decodeURIComponent(parts[1]) : null,
        obs: params.get('obs') === '1',
        desktop: params.get('desktop') === '1'
      };
    }
    return { name: 'library' };
  }

  function renderRoute() {
    if (currentView && typeof currentView.destroy === 'function') currentView.destroy();
    currentView = null;
    appEl.innerHTML = '';
    const route = parseRoute();
    if (route.name === 'builder') {
      currentView = mountBuilder(route.id);
    } else if (route.name === 'overlay') {
      setPageTitle('Overlay');
      currentView = HF.overlay.mountStandalone(
        appEl,
        route.id || (store.getLastComp() ? store.getLastComp().id : null),
        { obs: route.obs, desktop: route.desktop }
      );
    } else {
      currentView = mountLibrary();
    }
  }

  importInput.addEventListener('change', async () => {
    const file = importInput.files && importInput.files[0];
    importInput.value = '';
    if (!file) return;
    try {
      const text = await file.text();
      const payload = JSON.parse(text);
      const added = store.importComps(payload);
      if (!added) {
        HF.toast('El archivo no contiene composiciones válidas.', 'error');
        return;
      }
      HF.toast(`${added} composición${added === 1 ? '' : 'es'} importada${added === 1 ? '' : 's'}.`);
      if (parseRoute().name === 'library') renderRoute();
    } catch (error) {
      console.error(error);
      HF.toast('No se pudo importar el archivo JSON.', 'error');
    }
  });

  window.addEventListener('beforeunload', () => {
    if (currentView && typeof currentView.destroy === 'function') currentView.destroy();
  });

  if (window.HEXFORGE_OVERLAY_ONLY) {
    document.body.classList.add('overlay-route', 'obs-mode', 'desktop-overlay');
    const overlayComp = store.getLastComp();
    currentView = HF.overlay.mountStandalone(
      appEl,
      overlayComp ? overlayComp.id : null,
      { obs: true, desktop: true }
    );
  } else {
    window.addEventListener('hashchange', renderRoute);
    renderRoute();
  }
})();
