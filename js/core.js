/* Hexforge core: data indexes, formatting and TFT rules. */
(function () {
  'use strict';

  const HF = (window.Hexforge = window.Hexforge || {});
  const DATA = window.TFT_DATA;

  if (!DATA) {
    throw new Error('No se encontraron los datos de TFT (data/tft-set19.js).');
  }

  HF.data = DATA;
  HF.champions = DATA.champions.slice();
  HF.items = DATA.items.slice();
  HF.traits = DATA.traits.slice();

  const SCRIPT_URL = document.currentScript ? document.currentScript.src : window.location.href;
  HF.assetBase = new URL('../assets/', SCRIPT_URL).href;
  HF.placeholderUrl = new URL('placeholder.svg', HF.assetBase).href;

  HF.championsBySlug = Object.create(null);
  HF.itemsBySlug = Object.create(null);
  HF.traitsBySlug = Object.create(null);

  for (const champ of HF.champions) HF.championsBySlug[champ.slug] = champ;
  for (const item of HF.items) HF.itemsBySlug[item.slug] = item;
  for (const trait of HF.traits) HF.traitsBySlug[trait.slug] = trait;

  HF.STAGES = [
    {
      id: 'early',
      short: 'Temprano',
      tag: 'TEMPRANO',
      range: '2-1 → 3-7',
      hint: 'Nivel 4–6. Busca unidades de coste 1–2 y una base sólida.'
    },
    {
      id: 'mid',
      short: 'Medio',
      tag: 'MEDIO',
      range: '4-1 → 5-1',
      hint: 'Nivel 7–8. Coloca tu carry y empieza a completar sinergias.'
    },
    {
      id: 'late',
      short: 'Tardío',
      tag: 'TARDÍO',
      range: '5-2 → final',
      hint: 'Nivel 8–10. Tablero final, 2★ y los items definitivos.'
    }
  ];

  HF.stageById = (id) => HF.STAGES.find((s) => s.id === id) || HF.STAGES[0];

  HF.BOARD_COLS = 7;
  HF.BOARD_ROWS = 4;
  HF.BOARD_SIZE = HF.BOARD_COLS * HF.BOARD_ROWS;

  HF.COMPONENT_SLUGS = [
    'bf-sword',
    'recurve-bow',
    'needlessly-large-rod',
    'tear-of-the-goddess',
    'chain-vest',
    'negatron-cloak',
    'giants-belt',
    'sparring-gloves',
    'spatula',
    'frying_pan'
  ];

  HF.stageIcon = (id) =>
    id === 'early' ? 'I' : id === 'mid' ? 'II' : 'III';

  HF.uid = function uid(prefix) {
    const rand =
      window.crypto && window.crypto.randomUUID
        ? window.crypto.randomUUID().slice(0, 8)
        : Math.random().toString(36).slice(2, 10);
    return `${prefix || 'id'}_${Date.now().toString(36)}_${rand}`;
  };

  HF.clamp = (n, min, max) => Math.max(min, Math.min(max, n));

  HF.escapeHtml = function escapeHtml(value) {
    return String(value == null ? '' : value)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  };

  HF.escapeAttr = HF.escapeHtml;

  HF.formatText = function formatText(value) {
    const safe = HF.escapeHtml(value);
    return safe
      .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
      .replace(/\*([^*\n]+)\*/g, '<em>$1</em>')
      .replace(/\n/g, '<br>');
  };

  HF.formatDate = function formatDate(iso) {
    if (!iso) return '—';
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '—';
    return new Intl.DateTimeFormat('es', {
      day: '2-digit',
      month: 'short',
      hour: '2-digit',
      minute: '2-digit'
    }).format(date);
  };

  HF.championIcon = function championIcon(slug) {
    return new URL(`champions/${encodeURIComponent(slug)}.png`, HF.assetBase).href;
  };

  HF.itemIcon = function itemIcon(slug) {
    return new URL(`items/${encodeURIComponent(slug)}.png`, HF.assetBase).href;
  };

  HF.traitIcon = function traitIcon(slug) {
    return new URL(`traits/${encodeURIComponent(slug)}.svg`, HF.assetBase).href;
  };

  HF.tierLabel = function tierLabel(tier) {
    return (
      {
        bronze: 'Bronce',
        silver: 'Plata',
        gold: 'Oro',
        platinum: 'Prismático',
        legendary: 'Único',
        inactive: 'Inactivo'
      }[tier] || 'Bronce'
    );
  };

  HF.rowTier = function rowTier(row) {
    if (!row || !row.active) return 'inactive';
    const color = row.activeBonuses && row.activeBonuses[0] ? row.activeBonuses[0].color : '';
    return ['bronze', 'silver', 'gold', 'platinum', 'legendary'].includes(color)
      ? color
      : 'bronze';
  };

  HF.championImg = function championImg(slug, className) {
    return `<img class="${className || 'champ-img'}" src="${HF.championIcon(
      slug
    )}" alt="" loading="lazy" draggable="false" onerror="this.onerror=null;this.src='${HF.escapeAttr(
      HF.placeholderUrl
    )}'">`;
  };

  HF.itemImg = function itemImg(slug, className, alt) {
    return `<img class="${className || 'item-img'}" src="${HF.itemIcon(
      slug
    )}" alt="${HF.escapeAttr(alt || '')}" loading="lazy" draggable="false" onerror="this.onerror=null;this.src='${HF.escapeAttr(
      HF.placeholderUrl
    )}'">`;
  };

  HF.costClass = function costClass(cost) {
    if (cost === 1) return 'cost-1';
    if (cost === 2) return 'cost-2';
    if (cost === 3) return 'cost-3';
    if (cost === 4) return 'cost-4';
    if (cost === 5) return 'cost-5';
    if (cost === 7) return 'cost-7';
    return 'cost-0';
  };

  HF.costLabel = (cost) => (cost === 7 ? '7' : String(cost || '?'));

  HF.traitTypeLabel = function traitTypeLabel(type) {
    return type === 'class' ? 'Clase' : 'Origen';
  };

  HF.itemCategoryLabel = function itemCategoryLabel(category) {
    return (
      {
        component: 'Componente',
        completed: 'Objeto completo',
        emblem: 'Emblema',
        artifact: 'Artefacto'
      }[category] || 'Objeto'
    );
  };

  HF.itemCategoryShort = function itemCategoryShort(category) {
    return (
      {
        component: 'Comp.',
        completed: 'Completo',
        emblem: 'Emblema',
        artifact: 'Artefacto'
      }[category] || 'Objeto'
    );
  };

  HF.getChampion = (slug) => HF.championsBySlug[slug] || null;
  HF.getItem = (slug) => HF.itemsBySlug[slug] || null;
  HF.getTrait = (slug) => HF.traitsBySlug[slug] || null;

  HF.championTraits = function championTraits(champ) {
    if (!champ || !champ.traits) return [];
    return champ.traits.map((slug) => HF.traitsBySlug[slug]).filter(Boolean);
  };

  HF.emblemTraitSlug = function emblemTraitSlug(itemSlug) {
    if (!itemSlug || !/-emblem$/.test(itemSlug)) return null;
    const traitSlug = itemSlug.replace(/-emblem$/, '');
    return HF.traitsBySlug[traitSlug] ? traitSlug : null;
  };

  HF.uniqueNeeded = function uniqueNeeded(trait) {
    const seen = new Set();
    const out = [];
    for (const bonus of trait.bonuses || []) {
      if (!seen.has(bonus.needed)) {
        seen.add(bonus.needed);
        out.push(bonus.needed);
      }
    }
    return out;
  };

  HF.emptyStage = function emptyStage() {
    return {
      board: new Array(HF.BOARD_SIZE).fill(null),
      notes: ''
    };
  };

  HF.emptyComp = function emptyComp(name) {
    return {
      id: HF.uid('comp'),
      name: name || 'Nueva composición',
      notes: '',
      isExample: false,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
      stages: {
        early: HF.emptyStage(),
        mid: HF.emptyStage(),
        late: HF.emptyStage()
      }
    };
  };

  HF.normalizeUnit = function normalizeUnit(unit) {
    if (!unit || !HF.getChampion(unit.championSlug)) return null;
    return {
      championSlug: unit.championSlug,
      star: HF.clamp(Number(unit.star) || 2, 1, 3),
      items: Array.isArray(unit.items)
        ? unit.items.filter((slug) => !!HF.getItem(slug)).slice(0, 3)
        : [],
      note: typeof unit.note === 'string' ? unit.note : ''
    };
  };

  HF.normalizeComp = function normalizeComp(raw) {
    if (!raw || typeof raw !== 'object') return null;
    const base = HF.emptyComp(raw.name || 'Composición importada');
    const safeId =
      typeof raw.id === 'string' && /^[A-Za-z0-9_-]{1,80}$/.test(raw.id)
        ? raw.id
        : base.id;
    const comp = {
      ...base,
      id: safeId,
      name: String(raw.name || base.name).slice(0, 80),
      notes: typeof raw.notes === 'string' ? raw.notes.slice(0, 2000) : '',
      isExample: !!raw.isExample,
      createdAt: raw.createdAt || base.createdAt,
      updatedAt: raw.updatedAt || base.updatedAt,
      stages: {}
    };
    for (const stage of HF.STAGES) {
      const rawStage = raw.stages && raw.stages[stage.id];
      const board = new Array(HF.BOARD_SIZE).fill(null);
      if (rawStage && Array.isArray(rawStage.board)) {
        rawStage.board.slice(0, HF.BOARD_SIZE).forEach((unit, index) => {
          board[index] = HF.normalizeUnit(unit);
        });
      }
      comp.stages[stage.id] = {
        board,
        notes:
          rawStage && typeof rawStage.notes === 'string'
            ? rawStage.notes.slice(0, 2000)
            : ''
      };
    }
    return comp;
  };

  HF.boardUnits = function boardUnits(board) {
    if (!Array.isArray(board)) return [];
    const out = [];
    board.forEach((unit, index) => {
      if (unit && HF.getChampion(unit.championSlug)) out.push({ ...unit, index });
    });
    return out;
  };

  HF.firstEmptyIndex = function firstEmptyIndex(board) {
    for (let i = 0; i < HF.BOARD_SIZE; i += 1) {
      if (!board[i]) return i;
    }
    return -1;
  };

  /**
   * Trait counts for a board. Unique champions count once, except traits whose
   * countingMode is starLevel (K/DA). Emblems add one point of their trait.
   */
  HF.computeSynergies = function computeSynergies(board) {
    const counts = new Map();
    const uniqueSlugs = new Set();
    let unitCount = 0;

    const add = (traitSlug, amount) => {
      if (!HF.traitsBySlug[traitSlug]) return;
      counts.set(traitSlug, (counts.get(traitSlug) || 0) + amount);
    };

    for (const unit of Array.isArray(board) ? board : []) {
      if (!unit) continue;
      const champ = HF.getChampion(unit.championSlug);
      if (!champ) continue;
      unitCount += 1;
      if (uniqueSlugs.has(champ.slug)) continue;
      uniqueSlugs.add(champ.slug);
      const star = HF.clamp(Number(unit.star) || 2, 1, 3);
      for (const traitSlug of champ.traits || []) {
        const trait = HF.getTrait(traitSlug);
        if (!trait) continue;
        add(traitSlug, trait.countingMode === 'starLevel' ? star : 1);
      }
      for (const itemSlug of unit.items || []) {
        const traitSlug = HF.emblemTraitSlug(itemSlug);
        if (traitSlug) add(traitSlug, 1);
      }
    }

    const rows = [];
    for (const [slug, count] of counts.entries()) {
      const trait = HF.getTrait(slug);
      if (!trait) continue;
      const bonuses = (trait.bonuses || []).slice().sort((a, b) => a.needed - b.needed);
      const firstNeeded = bonuses.length ? bonuses[0].needed : 1;
      const reached = bonuses.filter((b) => b.needed <= count);
      const activeNeeded = reached.length
        ? Math.max.apply(
            null,
            reached.map((b) => b.needed)
          )
        : 0;
      const activeBonuses = reached.filter((b) => b.needed === activeNeeded);
      const next = bonuses.find((b) => b.needed > count) || null;
      rows.push({
        trait,
        count,
        active: count >= firstNeeded,
        activeNeeded,
        activeBonuses,
        next,
        needed: HF.uniqueNeeded(trait)
      });
    }

    rows.sort((a, b) => {
      if (a.active !== b.active) return a.active ? -1 : 1;
      if (b.count !== a.count) return b.count - a.count;
      if (a.trait.type !== b.trait.type) return a.trait.type === 'origin' ? -1 : 1;
      return a.trait.name.localeCompare(b.trait.name);
    });

    return { rows, unitCount, uniqueCount: uniqueSlugs.size };
  };

  HF.activeTraitSummary = function activeTraitSummary(board, limit) {
    const { rows } = HF.computeSynergies(board);
    return rows.filter((r) => r.active).slice(0, limit || 99);
  };

  HF.findChampionItem = function findChampionItem(champ, index) {
    if (!champ || !champ.recommended) return [];
    const slug = champ.recommended[index];
    return slug ? HF.getItem(slug) : null;
  };

  HF.copyBoard = function copyBoard(board) {
    return board.map((unit) => (unit ? JSON.parse(JSON.stringify(unit)) : null));
  };

  HF.countFilled = (board) => HF.boardUnits(board).length;

  HF.debounce = function debounce(fn, wait) {
    let timer = null;
    return function debounced() {
      const args = arguments;
      const context = this;
      clearTimeout(timer);
      timer = setTimeout(() => fn.apply(context, args), wait);
    };
  };

  HF.toast = function toast(message, type) {
    const region = document.getElementById('toast-region');
    if (!region) return;
    const node = document.createElement('div');
    node.className = `toast ${type || ''}`.trim();
    node.textContent = message;
    region.appendChild(node);
    requestAnimationFrame(() => node.classList.add('is-visible'));
    setTimeout(() => {
      node.classList.remove('is-visible');
      setTimeout(() => node.remove(), 220);
    }, 2600);
  };
})();
