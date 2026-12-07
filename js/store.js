/* Hexforge persistence: localStorage state, sample comp and subscriptions. */
(function () {
  'use strict';

  const HF = window.Hexforge;
  const STORAGE_KEY = 'hexforge:v1';
  const CHANNEL_NAME = 'hexforge-sync';

  function makeUnit(championSlug, star, items) {
    return {
      championSlug,
      star: star || 2,
      items: (items || []).filter((slug) => !!HF.getItem(slug)).slice(0, 3),
      note: ''
    };
  }

  function buildSampleComp() {
    const comp = HF.emptyComp('Pentakill · Ejemplo');
    comp.isExample = true;
    comp.notes =
      'Composición de ejemplo para que veas cómo funciona Hexforge. Edita, borra o crea la tuya.';

    const early = comp.stages.early.board;
    early[24] = makeUnit('gnar', 1, ['guinsoos-rageblade']);
    early[16] = makeUnit('olaf', 1, ['gargoyle-stoneplate']);
    early[26] = makeUnit('karthus', 1, ['blue-buff2']);
    early[22] = makeUnit('viego', 1, ['hand-of-justice']);
    comp.stages.early.notes =
      'Sube nivel 4 y juega la copia más fuerte. No gastes oro en refills.';

    const mid = comp.stages.mid.board;
    mid[15] = makeUnit('olaf', 2, ['gargoyle-stoneplate', 'spiritvisage']);
    mid[17] = makeUnit('yorick', 2, ['sunfire-cape']);
    mid[22] = makeUnit('viego', 2, ['hand-of-justice']);
    mid[24] = makeUnit('gnar', 2, ['guinsoos-rageblade', 'giant-slayer']);
    mid[26] = makeUnit('karthus', 2, ['blue-buff2', 'jeweled-gauntlet']);
    comp.stages.mid.notes =
      'Nivel 7: rueda por Olaf y Yorick. Guarda oro para subir a 8.';

    const late = comp.stages.late.board;
    late[15] = makeUnit('olaf', 2, ['gargoyle-stoneplate', 'spiritvisage', 'sunfire-cape']);
    late[17] = makeUnit('yorick', 2, ['gargoyle-stoneplate', 'spiritvisage', 'sunfire-cape']);
    late[19] = makeUnit('mordekaiser', 2, ['guinsoos-rageblade', 'bloodthirster', 'titans-resolve']);
    late[22] = makeUnit('viego', 2, ['infinity-edge', 'hand-of-justice', 'edge-of-night']);
    late[23] = makeUnit('kayle', 2, ['guinsoos-rageblade', 'jeweled-gauntlet', 'guardbreaker']);
    late[24] = makeUnit('gnar', 2, ['guinsoos-rageblade', 'giant-slayer', 'hextech-gunblade']);
    late[26] = makeUnit('karthus', 2, ['blue-buff2', 'jeweled-gauntlet', 'giant-slayer']);
    comp.stages.late.notes =
      'Pentakill 7 activo. Mantén a Mordekaiser delante y a Kayle/Gnar protegidos.';

    return comp;
  }

  const DEFAULT_SETTINGS = {
    overlayAlpha: 0.58,
    overlayScale: 1,
    overlayUiVersion: 2,
    overlayStage: {},
    lastCompId: null
  };

  function freshState(withSample) {
    return {
      version: 1,
      comps: withSample ? [buildSampleComp()] : [],
      seeded: true,
      settings: { ...DEFAULT_SETTINGS }
    };
  }

  function normalizeState(raw) {
    const state = {
      version: 1,
      comps: [],
      seeded: true,
      settings: { ...DEFAULT_SETTINGS }
    };
    if (!raw || typeof raw !== 'object') return state;
    if (Array.isArray(raw.comps)) {
      state.comps = raw.comps.map(HF.normalizeComp).filter(Boolean);
    }
    if (raw.settings && typeof raw.settings === 'object') {
      state.settings = {
        ...DEFAULT_SETTINGS,
        ...raw.settings,
        overlayAlpha: HF.clamp(Number(raw.settings.overlayAlpha) || 0.58, 0.25, 1),
        overlayScale: HF.clamp(Number(raw.settings.overlayScale) || 1, 0.75, 1.5),
        overlayStage:
          raw.settings.overlayStage && typeof raw.settings.overlayStage === 'object'
            ? raw.settings.overlayStage
            : {}
      };
      if (raw.settings.overlayUiVersion !== 2) {
        state.settings.overlayAlpha = 0.58;
        state.settings.overlayUiVersion = 2;
      }
    }
    state.seeded = raw.seeded !== false;
    return state;
  }

  let available = true;
  try {
    const probe = '__hexforge_probe__';
    window.localStorage.setItem(probe, '1');
    window.localStorage.removeItem(probe);
  } catch (error) {
    available = false;
  }

  const listeners = new Set();
  let channel = null;
  if ('BroadcastChannel' in window) {
    try {
      channel = new BroadcastChannel(CHANNEL_NAME);
    } catch (error) {
      channel = null;
    }
  }

  function load() {
    if (!available) return freshState(true);
    let rawText = null;
    try {
      rawText = window.localStorage.getItem(STORAGE_KEY);
    } catch (error) {
      return freshState(true);
    }
    if (rawText == null) {
      const seeded = freshState(true);
      persist(seeded, false);
      return seeded;
    }
    try {
      const parsed = JSON.parse(rawText);
      const state = normalizeState(parsed);
      if (!parsed || !parsed.settings || parsed.settings.overlayUiVersion !== 2) {
        persist(state, false);
      }
      return state;
    } catch (error) {
      console.warn('Hexforge: no se pudo leer el estado guardado.', error);
      return freshState(false);
    }
  }

  function persist(state, shouldBroadcast) {
    if (available) {
      try {
        window.localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
      } catch (error) {
        available = false;
        HF.toast('No se pudo guardar en localStorage. Revisa el espacio del navegador.', 'error');
      }
    }
    if (shouldBroadcast && channel) {
      try {
        channel.postMessage({ type: 'state-changed', at: Date.now() });
      } catch (error) {
        /* noop */
      }
    }
  }

  const store = {
    state: load(),
    storageKey: STORAGE_KEY,
    isPersistent: () => available,

    subscribe(fn) {
      listeners.add(fn);
      return () => listeners.delete(fn);
    },

    emit(detail) {
      for (const fn of listeners) {
        try {
          fn(detail || {});
        } catch (error) {
          console.error(error);
        }
      }
    },

    save(options) {
      persist(this.state, !options || options.broadcast !== false);
      this.emit({ type: 'save' });
    },

    refreshFromStorage() {
      if (!available) return;
      try {
        const rawText = window.localStorage.getItem(STORAGE_KEY);
        if (rawText == null) return;
        this.state = normalizeState(JSON.parse(rawText));
        this.emit({ type: 'external' });
      } catch (error) {
        /* ignore malformed external state */
      }
    },

    getComp(id) {
      return this.state.comps.find((comp) => comp.id === id) || null;
    },

    getLastComp() {
      const id = this.state.settings.lastCompId;
      return this.getComp(id) || this.state.comps[0] || null;
    },

    createComp(name) {
      const comp = HF.emptyComp(name || 'Nueva composición');
      this.state.comps.unshift(comp);
      this.state.settings.lastCompId = comp.id;
      this.save();
      return comp;
    },

    updateComp(id, updater) {
      const comp = this.getComp(id);
      if (!comp) return null;
      if (typeof updater === 'function') updater(comp);
      comp.updatedAt = new Date().toISOString();
      this.state.settings.lastCompId = comp.id;
      this.save();
      return comp;
    },

    touchComp(id) {
      const comp = this.getComp(id);
      if (!comp) return;
      comp.updatedAt = new Date().toISOString();
      this.save();
    },

    deleteComp(id) {
      const index = this.state.comps.findIndex((comp) => comp.id === id);
      if (index < 0) return false;
      this.state.comps.splice(index, 1);
      if (this.state.settings.lastCompId === id) {
        this.state.settings.lastCompId = this.state.comps[0] ? this.state.comps[0].id : null;
      }
      this.save();
      return true;
    },

    duplicateComp(id) {
      const source = this.getComp(id);
      if (!source) return null;
      const copy = HF.normalizeComp(JSON.parse(JSON.stringify(source)));
      copy.id = HF.uid('comp');
      copy.name = `${source.name} · copia`.slice(0, 80);
      copy.isExample = false;
      copy.createdAt = new Date().toISOString();
      copy.updatedAt = new Date().toISOString();
      const index = this.state.comps.findIndex((comp) => comp.id === id);
      this.state.comps.splice(index + 1, 0, copy);
      this.state.settings.lastCompId = copy.id;
      this.save();
      return copy;
    },

    setSettings(patch) {
      this.state.settings = { ...this.state.settings, ...patch };
      if (patch && patch.overlayAlpha != null) {
        this.state.settings.overlayAlpha = HF.clamp(Number(patch.overlayAlpha), 0.25, 1);
      }
      if (patch && patch.overlayScale != null) {
        this.state.settings.overlayScale = HF.clamp(Number(patch.overlayScale), 0.75, 1.5);
      }
      this.save({ broadcast: false });
    },

    getOverlayStage(compId) {
      const value = this.state.settings.overlayStage[compId];
      return HF.STAGES.some((stage) => stage.id === value) ? value : 'late';
    },

    setOverlayStage(compId, stageId) {
      if (!HF.STAGES.some((stage) => stage.id === stageId)) return;
      this.state.settings.overlayStage = {
        ...this.state.settings.overlayStage,
        [compId]: stageId
      };
      this.save({ broadcast: false });
    },

    exportAll() {
      return {
        app: 'hexforge',
        version: 1,
        exportedAt: new Date().toISOString(),
        comps: this.state.comps
      };
    },

    importComps(payload) {
      let incoming = [];
      if (Array.isArray(payload)) incoming = payload;
      else if (payload && Array.isArray(payload.comps)) incoming = payload.comps;
      const normalized = incoming.map(HF.normalizeComp).filter(Boolean);
      let added = 0;
      const existingIds = new Set(this.state.comps.map((comp) => comp.id));
      for (const comp of normalized) {
        if (existingIds.has(comp.id)) comp.id = HF.uid('comp');
        existingIds.add(comp.id);
        this.state.comps.unshift(comp);
        added += 1;
      }
      if (added) this.save();
      return added;
    },

    stats() {
      return {
        comps: this.state.comps.length,
        units: this.state.comps.reduce(
          (total, comp) =>
            total +
            HF.STAGES.reduce(
              (stageTotal, stage) => stageTotal + HF.countFilled(comp.stages[stage.id].board),
              0
            ),
          0
        )
      };
    }
  };

  if (channel) {
    channel.addEventListener('message', (event) => {
      if (event.data && event.data.type === 'state-changed') store.refreshFromStorage();
    });
  }

  window.addEventListener('storage', (event) => {
    if (event.key === STORAGE_KEY) store.refreshFromStorage();
  });

  HF.store = store;
  HF.buildSampleComp = buildSampleComp;
})();
