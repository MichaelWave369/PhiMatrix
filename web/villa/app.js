'use strict';
(() => {
  const $ = id => document.getElementById(id);
  const DAY = 86400000, J1970 = 2440587.5;
  const DEFAULT = Object.freeze({ schema: 'phimatrix.villa.session/1', epoch_jd: 2461376, tick: 0, rate: 3600, latitude: 43.77, longitude: 11.25, delta_t: 69.2, projection: 0, target_ra: 0, target_dec: 0, rotation: 0, solar_offset: 0, sidereal_offset: 0, zoom: 1, show_light: true, mode: 'modern', archive: 'terrestrial', pan_x: 0, pan_y: 0 });
  const minJD = Date.parse('1800-01-01T00:00:00Z') / DAY + J1970;
  const maxJD = Date.parse('2200-12-31T00:00:00Z') / DAY + J1970;
  const presets = { florence: [43.77, 11.25], greenwich: [51.4779, 0], tromso: [69.6492, 18.9553], sydney: [-33.8688, 151.2093] };
  const artifacts = {
    terrestrial: { file: 'villa-terrestrial-1858.jpg', id: 'V01', title: 'Nuovo planisferio cosmografico orografico universale', translation: 'New universal cosmographic and orographic planisphere. Title excerpt, visually transcribed from the preserved image.', source: 'https://www.loc.gov/item/2019360485/', alt: 'Ignazio Villa’s terrestrial planisphere, circa 1858, Library of Congress' },
    celestial: { file: 'villa-celestial-1858.jpg', id: 'V02', title: 'Ipotesi relativa alla sviluppata origine del Creato sulla teoria fluidale elettro-magnetica', translation: 'Hypothesis concerning the developed origin of Creation according to the fluidal electromagnetic theory. Title transcription; original equations are not established.', source: 'https://www.loc.gov/item/2013593224/', alt: 'Ignazio Villa’s celestial planisphere and historical electromagnetic hypothesis, 1858, Library of Congress' }
  };
  let state = { ...DEFAULT }, playing = false, data = null, pending = false, dirty = false, sourcesLoaded = false;
  function finite(value, min, max) { return typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max; }
  function currentJD(s = state) { return s.epoch_jd + (s.tick * s.rate / 5) / 86400; }
  function validate(config) {
    if (!config || typeof config !== 'object' || Array.isArray(config) || config.schema !== DEFAULT.schema) throw new Error('Choose a Villa session file with schema version 1.');
    const keys = Object.keys(DEFAULT);
    if (Object.keys(config).some(k => !keys.includes(k)) || keys.some(k => !(k in config))) throw new Error('The session has missing or unknown fields.');
    for (const [key, low, high] of [['epoch_jd', minJD, maxJD - 1e-8], ['tick', -1e9, 1e9], ['rate', -86400, 86400], ['latitude', -90, 90], ['longitude', -180, 180], ['delta_t', -1000, 1000], ['projection', 0, 2], ['target_ra', 0, 360], ['target_dec', -90, 90], ['rotation', -180, 180], ['solar_offset', -180, 180], ['sidereal_offset', -180, 180], ['zoom', 1, 4], ['pan_x', -3000, 3000], ['pan_y', -3000, 3000]]) {
      if (!finite(config[key], low, high)) throw new Error(`Invalid session field: ${key}.`);
    }
    if (![1, 60, 3600, 86400].includes(Math.abs(config.rate)) || !Number.isInteger(config.tick) || !Number.isInteger(config.projection) || typeof config.show_light !== 'boolean' || !['modern', 'archive'].includes(config.mode) || !['terrestrial', 'celestial'].includes(config.archive)) throw new Error('The session has an unsupported mode, clock rate or setting.');
    if (!finite(currentJD(config), minJD, maxJD - 1e-8)) throw new Error('The session time is outside the solar model’s date range.');
    return Object.fromEntries(keys.map(key => [key, config[key]]));
  }
  function notice(message) { $('notice').textContent = message; }
  function persist() { try { localStorage.setItem('phimatrix.villa.session.v1', JSON.stringify(state)); } catch (_) { /* Session export remains available. */ } }
  try { const saved = localStorage.getItem('phimatrix.villa.session.v1'); if (saved) state = validate(JSON.parse(saved)); } catch (_) { notice('The saved session could not be restored. Starting at the default reference.'); }
  function clock(hours) { let t = Math.floor(((hours * 3600) % 86400 + 86400) % 86400 + 1e-6); return [Math.floor(t / 3600), Math.floor(t / 60) % 60, t % 60].map(v => String(v).padStart(2, '0')).join(':'); }
  function timeOfDay(seconds) { return clock(seconds / 3600).slice(0, 5); }
  function dateForJD(jd) { return new Date((jd - J1970) * DAY); }
  function signed(v) { return ((v + 180) % 360 + 360) % 360 - 180; }
  function number(id) { const input = $(id); if (!input.checkValidity() || input.value.trim() === '') throw new Error(`Check ${input.labels?.[0]?.textContent.trim() || id}.`); const n = Number(input.value); if (!Number.isFinite(n)) throw new Error('Enter a finite number.'); return n; }
  function setPlaying(value) { playing = value; $('play-pause').innerHTML = value ? '<svg class="button-icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M3 2H6V14H3ZM10 2H13V14H10Z"/></svg>' : '<svg class="button-icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 2L14 8L4 14Z"/></svg>';  $('play-pause').setAttribute('aria-label', value ? 'Pause simulation' : 'Play forward'); $('run-status').classList.toggle('running', value); $('run-status').lastChild.textContent = value ? (state.rate < 0 ? ' Reversing' : ' Playing') : ' Paused'; if (!value) persist(); }
  function rebase(jd) { if (!finite(jd, minJD, maxJD - 1e-8)) throw new Error('Choose a date from 1800 through 2200.'); state.epoch_jd = jd; state.tick = 0; }
  function syncControls() {
    $('latitude').value = state.latitude; $('longitude').value = state.longitude; $('delta-t').value = state.delta_t;
    $('delta-note').textContent = `${state.delta_t} s is the supplied TT − UT1 offset; no measured EOP feed is connected.`;
    $('projection').value = String(state.projection); $('target-ra').value = state.target_ra; $('target-dec').value = state.target_dec;
    $('rotation').value = state.rotation; $('solar-offset').value = state.solar_offset; $('sidereal-offset').value = state.sidereal_offset;
    $('speed').value = Math.abs(state.rate); $('show-light').checked = state.show_light; $('archive-kind').value = state.archive;
    const found = Object.entries(presets).find(([, p]) => p[0] === state.latitude && p[1] === state.longitude); $('location-preset').value = found?.[0] || 'custom';
    updateMode(); updateTimeControls(currentJD()); applyView();
  }
  function updateTimeControls(jd) { const date = dateForJD(jd), iso = date.toISOString(); if (document.activeElement !== $('date')) $('date').value = iso.slice(0, 10); if (document.activeElement !== $('time')) $('time').value = iso.slice(11, 19); if (document.activeElement !== $('timeline')) $('timeline').value = date.getUTCHours() * 3600 + date.getUTCMinutes() * 60 + date.getUTCSeconds(); }
  function ringMarkup(radius, inner, className) {
    let s = `<circle r="${radius}" class="ring-hit"/>`;
    for (let i = 0; i < 120; i++) {
      const a = i * 3 * Math.PI / 180, main = i % 5 === 0, outer = inner + (main ? 12 : 5);
      s += `<line x1="${Math.sin(a) * inner}" y1="${-Math.cos(a) * inner}" x2="${Math.sin(a) * outer}" y2="${-Math.cos(a) * outer}" class="ring-tick ${main ? '' : 'minor'}"/>`;
      if (main) s += `<text x="${Math.sin(a) * radius}" y="${-Math.cos(a) * radius}" class="ring-text ${className}" transform="rotate(${i * 3} ${Math.sin(a) * radius} ${-Math.cos(a) * radius})">${String(i / 5).padStart(2, '0')}</text>`;
    }
    return s;
  }
  $('solar-ring').innerHTML = ringMarkup(472, 489, '');
  $('sidereal-ring').innerHTML = ringMarkup(413, 432, 'sidereal-text');
  function path(points) { let drawing = false, s = ''; for (const p of points) { if (!p) { drawing = false; continue; } s += `${drawing ? 'L' : 'M'}${(p[0] * 354).toFixed(2)},${(-p[1] * 354).toFixed(2)} `; drawing = true; } return s; }
  function marker(point, color, label, shape) { if (!point) return ''; const x = point[0] * 354, y = -point[1] * 354; return `<g transform="translate(${x},${y})"><circle r="11" fill="${color}" opacity=".16"/>${shape === 'sun' ? `<circle r="5" fill="${color}"/><circle r="9" fill="none" stroke="${color}" stroke-width=".8"/>` : `<circle r="4" fill="${color}" stroke="#0b2831" stroke-width="1.5"/>`}<text x="10" y="-11" class="marker-label">${label}</text></g>`; }
  function lightColor(altitude) { if (altitude >= 0) return '#245761'; if (altitude >= -6) return '#23444f'; if (altitude >= -12) return '#1c3443'; if (altitude >= -18) return '#162a3b'; return '#102331'; }
  let lastCelestial = null;
  function renderCelestial(result) {
    lastCelestial = result.celestial || null;
    const sky=lastCelestial, view=$('celestial-view'), status=$('celestial-status'), stars=$('sky-stars'), table=$('sky-table');
    stars.replaceChildren(); table.replaceChildren();
    if (!sky || !sky.available) { view.hidden=true; status.textContent=sky?.reason || 'No catalog loaded'; return; }
    view.hidden=false;
    status.textContent='User-supplied catalog (unverified by server) · '+sky.catalog_count+' records · '+sky.visible_count+' geometrically above horizon';
    const select=$('sky-constellation'), prior=select.value;
    const labels=[...new Set(sky.stars.map(s=>s.constellation))].sort();
    select.replaceChildren(new Option('All catalog labels',''),...labels.map(s=>new Option(s,s)));
    if(labels.includes(prior)) select.value=prior;
    const rows=sky.stars.filter(s=>!select.value || s.constellation===select.value);
    $('sky-count').textContent=rows.length+' displayed · maximum 1,000 brightest above-horizon records before label filtering';
    const fragment=document.createDocumentFragment();
    for(const s of rows) {
      const dot=document.createElementNS('http://www.w3.org/2000/svg','circle');
      dot.setAttribute('cx',String(s.x*180)); dot.setAttribute('cy',String(-s.y*180));
      dot.setAttribute('r',String(Math.max(1.1,Math.min(4.5,4.2-s.mag*.48))));
      dot.setAttribute('class','sky-star');
      const title=document.createElementNS('http://www.w3.org/2000/svg','title'); title.textContent=s.name || 'HYG '+s.id; dot.append(title); fragment.append(dot);
    }
    stars.append(fragment);
    for(const s of rows.slice(0,12)) {
      const tr=document.createElement('tr');
      for(const value of [s.name || 'HYG '+s.id,s.mag.toFixed(2),s.altitude_deg.toFixed(2),s.hour_angle_deg.toFixed(2)]) { const td=document.createElement('td'); td.textContent=value; tr.append(td); }
      table.append(tr);
    }
  }
  $('sky-constellation').addEventListener('change',()=>renderCelestial({celestial:lastCelestial}));
  function renderMechanical(result) {
    const dial = result.mechanical;
    $('dial-mean-hand').setAttribute('transform', `rotate(${dial.mean_hour_deg})`);
    $('dial-apparent-hand').setAttribute('transform', `rotate(${dial.apparent_hour_deg})`);
    $('dial-mean-value').textContent = clock(dial.mean_hour_deg / 15);
    $('dial-apparent-value').textContent = clock(dial.apparent_solar_hours);
    const light = dial.daylight;
    $('dial-daylight').textContent = light.state === 'Normal' ? `Fixed-declination rise ${clock(light.rising_apparent_hours).slice(0,5)} · set ${clock(light.setting_apparent_hours).slice(0,5)} apparent solar time` : `Fixed-declination horizon state: ${light.state}`;
  }
  $('dial-scale').innerHTML = Array.from({ length: 24 }, (_, hour) => {
    const a = hour * Math.PI / 12, x = Math.sin(a), y = -Math.cos(a);
    return `<line x1="${x*137}" y1="${y*137}" x2="${x*146}" y2="${y*146}" stroke="#8a9b94"/><text x="${x*119}" y="${y*119+4}" class="dial-label">${String(hour).padStart(2,'0')}</text>`;
  }).join('');
  let waveConfig = { cells: 64, cfl: 0.5, steps: 32 }, waveResult = null, wavePlaying = false, waveGeneration = 0;
  function validateWave(c) {
    if (!c || typeof c !== 'object' || Array.isArray(c) || Object.keys(c).length !== 3 || !Object.keys(c).every(k=>['cells','cfl','steps'].includes(k)) || ![32,64,128,256].includes(c.cells) || ![0.25,0.5,1].includes(c.cfl) || !Number.isInteger(c.steps) || c.steps < 0 || c.steps > 1024) throw new Error('Unsupported manufactured-wave configuration.');
    return { cells: c.cells, cfl: c.cfl, steps: c.steps };
  }
  try { const prior = localStorage.getItem('phimatrix.fluidale.config.v1'); if (prior) waveConfig = validateWave(JSON.parse(prior)); } catch (_) { /* A rejected checkpoint uses the explicit default. */ }
  function waveControls() { $('wave-cells').value=String(waveConfig.cells); $('wave-cfl').value=String(waveConfig.cfl); $('wave-steps').value=String(waveConfig.steps); $('wave-step-value').textContent=String(waveConfig.steps); }
  function wavePause() { wavePlaying=false; $('wave-play').textContent='Play'; $('wave-play').setAttribute('aria-label','Play manufactured wave'); }
  function downloadJSON(value, filename) {
    const link=document.createElement('a'), url=URL.createObjectURL(new Blob([JSON.stringify(value,null,2)+'\n'],{type:'application/json'}));
    link.href=url; link.download=filename; link.click(); setTimeout(()=>URL.revokeObjectURL(url),1000);
  }
  async function refreshWave() {
    const config = validateWave(waveConfig), generation=++waveGeneration;
    try {
      const response=await fetch('/api/fluidale?'+new URLSearchParams(config));
      if (!response.ok) throw new Error(await response.text());
      const result=await response.json();
      if (result.schema !== 'phimatrix.fluidale.experiment/1' || result.classification !== 'MANUFACTURED_TEST') throw new Error('Unsupported manufactured-wave response.');
      if (generation !== waveGeneration) return null;
      waveResult=result;
      const curve=column=>result.samples.map((row,i)=>`${i?'L':'M'}${45+row[0]*645},${130-row[column]*950}`).join(' ');
      $('wave-numerical').setAttribute('d',curve(1)); $('wave-exact').setAttribute('d',curve(3));
      $('wave-status').textContent=`MANUFACTURED_TEST · t=${result.elapsed.toFixed(4)} · L₂ error ${result.l2_u_error.toExponential(3)} · energy ${result.energy.toExponential(4)} (initial ${result.initial_energy.toExponential(4)}) · mean u ${result.mean_u.toExponential(2)}`;
      try { localStorage.setItem('phimatrix.fluidale.config.v1',JSON.stringify(config)); } catch (_) { /* Export remains available. */ }
      return result;
    } catch (error) {
      if (generation !== waveGeneration) return null;
      wavePause(); waveResult=null; $('wave-numerical').removeAttribute('d'); $('wave-exact').removeAttribute('d'); $('wave-status').textContent=error.message; return null;
    }
  }
  $('wave-form').addEventListener('submit',event=>event.preventDefault());
  for (const id of ['wave-cells','wave-cfl']) $(id).addEventListener('change',()=>{wavePause();waveConfig=validateWave({cells:Number($('wave-cells').value),cfl:Number($('wave-cfl').value),steps:Number($('wave-steps').value)});refreshWave();});
  $('wave-steps').addEventListener('input',()=>{wavePause();waveConfig.steps=Number($('wave-steps').value);waveControls();refreshWave();});
  $('wave-play').addEventListener('click',()=>{if(wavePlaying){wavePause();return;}if(waveConfig.steps===1024)waveConfig.steps=0;wavePlaying=true;$('wave-play').textContent='Pause';$('wave-play').setAttribute('aria-label','Pause manufactured wave');waveControls();refreshWave();});
  $('wave-reset').addEventListener('click',()=>{wavePause();waveConfig.steps=0;waveControls();refreshWave();});
  $('wave-export').addEventListener('click',async()=>{wavePause();const result=await refreshWave();if(result)downloadJSON(result,'villa-manufactured-wave.json');});
  $('wave-import').addEventListener('change',async()=>{const file=$('wave-import').files[0];if(!file)return;try{if(file.size>131072)throw new Error('Wave experiment files must be smaller than 128 KiB.');const experiment=JSON.parse(await file.text());if(experiment.schema!=='phimatrix.fluidale.experiment/1'||experiment.classification!=='MANUFACTURED_TEST')throw new Error('Choose a manufactured-wave experiment version 1.');const candidate=validateWave(experiment.config);wavePause();waveConfig=candidate;waveControls();await refreshWave();notice('Manufactured-wave configuration replayed. Imported samples were recalculated by Rust.');}catch(error){notice('Wave import rejected: '+error.message);}finally{$('wave-import').value='';}});
  setInterval(()=>{if(!wavePlaying)return;waveConfig.steps=Math.min(1024,waveConfig.steps+2);if(waveConfig.steps===1024)wavePause();waveControls();refreshWave();},200);
  waveControls(); refreshWave();
  function render(result) {
    data = result;
    const sun = result.sun, events = result.events, view = result.view;
    $('solar-clock').textContent = clock(sun.apparent_solar_hours); $('mean-clock').textContent = clock(sun.mean_solar_hours); $('sidereal-clock').textContent = clock((result.gast_deg + result.longitude_deg) / 15);
    $('sun-altitude').textContent = `${sun.altitude_deg.toFixed(2)}°`; $('sun-azimuth').textContent = sun.azimuth_deg === null ? 'Undefined' : `${sun.azimuth_deg.toFixed(2)}°`;
    $('observer-label').textContent = `${Math.abs(result.latitude_deg).toFixed(2)}° ${result.latitude_deg < 0 ? 'S' : 'N'} / ${Math.abs(result.longitude_deg).toFixed(2)}° ${result.longitude_deg < 0 ? 'W' : 'E'}`;
    $('day-phase').textContent = sun.twilight;
    const absent = events.state === 'AlwaysAbove' ? 'Polar day' : events.state === 'AlwaysBelow' ? 'Polar night' : events.state === 'Grazing' ? 'Grazing' : 'No crossing';
    $('sunrise').textContent = events.rising_ut1_seconds.length ? events.rising_ut1_seconds.map(timeOfDay).join(', ') : absent;
    $('sunset').textContent = events.setting_ut1_seconds.length ? events.setting_ut1_seconds.map(timeOfDay).join(', ') : absent;
    $('solar-noon').textContent = timeOfDay(events.transit_ut1_seconds);
    $('daylight-fill').style.width = `${events.seconds_above / 864}%`;
    $('daylight-caption').textContent = `${Math.floor(events.seconds_above / 3600)}h ${Math.floor(events.seconds_above / 60) % 60}m above −0.833° · UT1 date · atmosphere & terrain not modeled`;
    $('julian-date').textContent = `UT1 JD ${result.ut1_jd.toFixed(6)} · MJD ${result.mjd_ut1.toFixed(6)}`;
    $('equation-time').textContent = `Equation of time ${sun.equation_of_time_minutes >= 0 ? '+' : ''}${sun.equation_of_time_minutes.toFixed(3)} min`;
    $('target-altitude').textContent = `Altitude ${result.target.altitude_deg.toFixed(2)}°`; $('target-azimuth').textContent = `Azimuth ${result.target.azimuth_deg === null ? 'undefined' : `${result.target.azimuth_deg.toFixed(2)}°`}`;
    $('illumination').innerHTML = view.illumination.map(([x, y, alt]) => `<rect x="${(x - 1 / 48) * 354}" y="${(-y - 1 / 48) * 354}" width="15.1" height="15.1" fill="${lightColor(alt)}"/>`).join('');
    $('graticule').innerHTML = view.grid.map(p => `<path class="grid-path" d="${path(p)}"/>`).join('');
    $('coastline').innerHTML = view.coast.map(p => `<path class="coast-path" d="${path(p)}"/>`).join('');
    $('terminator').setAttribute('d', path(view.terminator));
    $('markers').innerHTML = marker(view.subsolar, '#f3cb7e', 'SUN', 'sun') + marker(view.observer, '#8ce4cd', 'OBSERVER') + marker(view.target_subpoint, '#c7ace5', 'RA');
    renderOrbits(result); renderCelestial(result); renderMechanical(result); updateTimeControls(result.ut1_jd); applyView();
  }
  function renderOrbits(result) {
    const labels = { MarchEquinox: 'March equinox', JuneSolstice: 'June solstice', SeptemberEquinox: 'September equinox', DecemberSolstice: 'December solstice' };
    $('season-list').replaceChildren();
    for (const event of result.seasonal_events) {
      const cell = document.createElement('div'), name = document.createElement('span'), value = document.createElement('strong');
      name.textContent = labels[event.event]; value.textContent = dateForJD(event.ut1_jd).toISOString().replace('T', ' ').slice(0, 16);
      cell.append(name, value); $('season-list').appendChild(cell);
    }
    const model = result.planetary;
    $('orbit-status').textContent = model.available ? 'Geometric Kepler approximation · all eight fitted bodies · TDB ≈ TT' : model.reason;
    $('orbit-views').hidden = !model.available; $('orbit-table').replaceChildren();
    if (!model.available) { $('inner-orbits').replaceChildren(); $('outer-orbits').replaceChildren(); return; }
    const colors = ['#a1a29e', '#e5bd7d', '#87d2c1', '#d48b73', '#d7bca5', '#bcb78c', '#8bc8d1', '#8f9fd7'];
    const diagram = (bodies, extent) => {
      let output = '<line x1="-280" y1="0" x2="280" y2="0" class="orbit-axis"/><line x1="0" y1="-280" x2="0" y2="280" class="orbit-axis"/><circle r="6" fill="#edc77f"/><text x="11" y="-9" class="orbit-label">SUN</text>';
      const scale = 280 / extent;
      for (const body of bodies) {
        const color = colors[body.id - 1];
        const curve = body.ellipse_au.map((point, i) => `${i ? 'L' : 'M'}${(point[0] * scale).toFixed(2)},${(-point[1] * scale).toFixed(2)}`).join(' ');
        const x = body.heliocentric_au[0] * scale, y = -body.heliocentric_au[1] * scale;
        output += `<path d="${curve}" fill="none" stroke="${color}" stroke-width=".8" opacity=".65"/><circle cx="${x}" cy="${y}" r="4" fill="${color}"/><text x="${x + 8}" y="${y - 8}" class="orbit-label">${body.id === 3 ? 'EMB' : body.name.toUpperCase()}</text>`;
      }
      return output;
    };
    $('inner-orbits').innerHTML = diagram(model.bodies.filter(body => body.id <= 4), 1.8);
    $('outer-orbits').innerHTML = diagram(model.bodies.filter(body => body.id >= 5), 32);
    for (const body of model.bodies) {
      const row = document.createElement('tr');
      for (const value of [body.name, body.distance_au.toFixed(6), body.eccentricity.toFixed(6), body.inclination_deg.toFixed(5), body.apparent_longitude_rate_deg_day === null ? '—' : body.apparent_longitude_rate_deg_day.toFixed(5)]) {
        const cell = document.createElement('td'); cell.textContent = value; row.appendChild(cell);
      }
      $('orbit-table').appendChild(row);
    }
  }
  function applyView() {
    const jd = data?.ut1_jd ?? currentJD(), date = dateForJD(jd), hours = date.getUTCHours() + date.getUTCMinutes() / 60 + date.getUTCSeconds() / 3600;
    $('world-view').setAttribute('transform', `rotate(${state.rotation}) scale(${state.zoom})`);
    $('solar-ring').setAttribute('transform', `rotate(${-hours * 15 + state.solar_offset})`);
    $('sidereal-ring').setAttribute('transform', `rotate(${-(data?.gast_deg || 0) + state.sidereal_offset})`);
    $('illumination').style.display = state.show_light ? '' : 'none'; $('terminator').style.display = state.show_light ? '' : 'none';
    $('archive-pan').style.transform = `translate(${state.pan_x}px,${state.pan_y}px) rotate(${state.rotation}deg) scale(${state.zoom})`;
    $('zoom-label').textContent = `${state.zoom.toFixed(1)}×`;
    for (const [name, value] of [['rotation', state.rotation], ['solar-offset', state.solar_offset], ['sidereal-offset', state.sidereal_offset]]) $(name + '-value').textContent = `${Math.round(value)}°`;
  }
  function updateMode() {
    const archive = state.mode === 'archive', art = artifacts[state.archive];
    $('mode-modern').setAttribute('aria-pressed', !archive); $('mode-archive').setAttribute('aria-pressed', archive);
    $('modern-scene').hidden = archive; $('archive-scene').hidden = !archive; $('archive-note').hidden = !archive; $('archive-field').hidden = !archive; $('projection-field').hidden = archive;
    document.querySelectorAll('.modern-only').forEach(el => { el.hidden = archive; });
    $('mode-caption').textContent = archive ? 'ORIGINAL ARTWORK · MODERN READOUTS' : 'MODERN VALIDATED · APPROXIMATE SOLAR MODEL';
    $('stage-label').textContent = archive ? `${art.id} · ${state.archive.toUpperCase()} PLANISPHERE` : ['SOUTH-POLAR REFERENCE', 'NORTH-POLAR REFERENCE', 'OBSERVER-CENTERED REFERENCE'][state.projection];
    $('stage-credit').textContent = archive ? 'Library of Congress · preserved derivative · master scan pending' : 'Made with Natural Earth · spherical reference projection';
    $('archive-image').src = `/assets/${art.file}`; $('archive-image').alt = art.alt;
    $('archive-description').textContent = art.title; $('archive-translation').textContent = `${art.translation} Drag to pan; zoom and rotate to inspect. No geometric calibration or animated historical reconstruction is claimed.`;
    $('archive-source').href = art.source;
  }
  async function refresh() {
    if (pending) { dirty = true; return; }
    pending = true; dirty = false;
    const params = new URLSearchParams({ epoch: state.epoch_jd, tick: state.tick, rate: state.rate, lat: state.latitude, lon: state.longitude, dt: state.delta_t, projection: state.projection, ra: state.target_ra, dec: state.target_dec });
    try {
      const response = await fetch(`/api/instrument?${params}`); if (!response.ok) throw new Error(await response.text());
      const result = await response.json(); if (result.schema !== 'phimatrix.villa.snapshot/1') throw new Error('Unsupported instrument response.');
      render(result);
    } catch (error) { setPlaying(false); notice(error.message); }
    finally { pending = false; if (dirty) refresh(); }
  }
  function change(action, rerender = true) { try { action(); validate(state); persist(); notice(''); if (rerender) refresh(); else applyView(); } catch (e) { setPlaying(false); notice(e.message); } }
  function changeTime() { change(() => { const date = $('date').value, time = $('time').value; if (!date || !time) throw new Error('Enter a valid date and time.'); const milliseconds = Date.parse(`${date}T${time}Z`); rebase(milliseconds / DAY + J1970); setPlaying(false); }); }
  $('observer-form').addEventListener('submit', event => { event.preventDefault(); change(() => { state.latitude = number('latitude'); state.longitude = number('longitude'); const found = Object.entries(presets).find(([, p]) => p[0] === state.latitude && p[1] === state.longitude); $('location-preset').value = found?.[0] || 'custom'; }); });
  $('location-preset').addEventListener('change', () => { if (presets[$('location-preset').value]) change(() => { [state.latitude, state.longitude] = presets[$('location-preset').value]; $('latitude').value = state.latitude; $('longitude').value = state.longitude; }); });
  $('delta-t').addEventListener('change', () => change(() => { state.delta_t = number('delta-t'); $('delta-note').textContent = `${state.delta_t} s is the supplied TT − UT1 offset; no measured EOP feed is connected.`; }));
  $('projection').addEventListener('change', () => change(() => { state.projection = Number($('projection').value); updateMode(); }));
  for (const [id, field] of [['target-ra', 'target_ra'], ['target-dec', 'target_dec']]) $(id).addEventListener('change', () => change(() => { state[field] = number(id); }));
  for (const [id, field] of [['rotation', 'rotation'], ['solar-offset', 'solar_offset'], ['sidereal-offset', 'sidereal_offset']]) $(id).addEventListener('input', () => change(() => { state[field] = Number($(id).value); }, false));
  $('show-light').addEventListener('change', () => change(() => { state.show_light = $('show-light').checked; }, false));
  $('date').addEventListener('change', changeTime); $('time').addEventListener('change', changeTime);
  $('timeline').addEventListener('input', () => change(() => { const date = $('date').value; if (!date) throw new Error('Choose a date first.'); rebase(Date.parse(`${date}T00:00:00Z`) / DAY + J1970 + Number($('timeline').value) / 86400); setPlaying(false); }));
  $('now').addEventListener('click', () => change(() => { rebase(Date.now() / DAY + J1970); setPlaying(false); }));
  $('play-pause').addEventListener('click', () => { if (playing) setPlaying(false); else { change(() => { rebase(currentJD()); state.rate = Math.abs(state.rate); }); setPlaying(true); } });
  $('rewind').addEventListener('click', () => { change(() => { rebase(currentJD()); state.rate = -Math.abs(state.rate); }); setPlaying(true); });
  $('speed').addEventListener('change', () => change(() => { rebase(currentJD()); state.rate = Number($('speed').value) * Math.sign(state.rate || 1); }));
  $('reset').addEventListener('click', () => { setPlaying(false); state = { ...DEFAULT }; syncControls(); persist(); notice('Reference session reset.'); refresh(); });
  for (const [id, mode] of [['mode-modern', 'modern'], ['mode-archive', 'archive']]) $(id).addEventListener('click', () => change(() => { state.mode = mode; state.zoom = 1; state.rotation = 0; state.pan_x = 0; state.pan_y = 0; syncControls(); }, false));
  $('archive-kind').addEventListener('change', () => change(() => { state.archive = $('archive-kind').value; state.pan_x = state.pan_y = 0; state.zoom = 1; updateMode(); }, false));
  function zoom(amount) { change(() => { state.zoom = Math.max(1, Math.min(4, Math.round((state.zoom + amount) * 10) / 10)); }, false); }
  $('zoom-in').addEventListener('click', () => zoom(.2)); $('zoom-out').addEventListener('click', () => zoom(-.2));
  $('view-home').addEventListener('click', () => change(() => { state.zoom = 1; state.rotation = state.solar_offset = state.sidereal_offset = 0; state.pan_x = state.pan_y = 0; syncControls(); }, false));
  $('instrument').addEventListener('keydown', event => { if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return; event.preventDefault(); if (event.key === 'ArrowUp' || event.key === 'ArrowDown') zoom(event.key === 'ArrowUp' ? .2 : -.2); else change(() => { state.rotation = signed(state.rotation + (event.key === 'ArrowRight' ? 5 : -5)); $('rotation').value = state.rotation; }, false); });
  let drag = null;
  $('instrument').addEventListener('pointerdown', event => { const r = $('instrument').getBoundingClientRect(), x = event.clientX - (r.x + r.width / 2), y = event.clientY - (r.y + r.height / 2), radius = Math.hypot(x, y) / r.width * 1100; const field = radius > 445 ? 'solar_offset' : radius > 385 ? 'sidereal_offset' : 'rotation'; drag = { field, angle: Math.atan2(y, x), value: state[field] }; $('instrument').setPointerCapture(event.pointerId); });
  $('instrument').addEventListener('pointermove', event => { if (!drag) return; const r = $('instrument').getBoundingClientRect(), angle = Math.atan2(event.clientY - r.y - r.height / 2, event.clientX - r.x - r.width / 2); state[drag.field] = signed(drag.value + (angle - drag.angle) * 180 / Math.PI); const id = { rotation: 'rotation', solar_offset: 'solar-offset', sidereal_offset: 'sidereal-offset' }[drag.field]; $(id).value = state[drag.field]; applyView(); });
  for (const event of ['pointerup', 'pointercancel']) $('instrument').addEventListener(event, () => { drag = null; persist(); });
  let pan = null;
  $('archive-scene').addEventListener('pointerdown', event => { pan = { x: event.clientX, y: event.clientY, sx: state.pan_x, sy: state.pan_y }; $('archive-scene').setPointerCapture(event.pointerId); });
  $('archive-scene').addEventListener('pointermove', event => { if (!pan) return; state.pan_x = Math.max(-3000, Math.min(3000, pan.sx + event.clientX - pan.x)); state.pan_y = Math.max(-3000, Math.min(3000, pan.sy + event.clientY - pan.y)); applyView(); });
  for (const event of ['pointerup', 'pointercancel']) $('archive-scene').addEventListener(event, () => { pan = null; persist(); });
  $('export').addEventListener('click', () => { setPlaying(false); try { validate(state); const link = document.createElement('a'), url = URL.createObjectURL(new Blob([JSON.stringify(state, null, 2) + '\n'], { type: 'application/json' })); link.href = url; link.download = 'villa-session.json'; link.click(); setTimeout(() => URL.revokeObjectURL(url), 1000); notice('Session exported. Import it to replay the same tick and settings.'); } catch (e) { notice(e.message); } });
  $('import').addEventListener('change', async () => { const file = $('import').files[0]; if (!file) return; try { if (file.size > 16384) throw new Error('Session files must be smaller than 16 KiB.'); const candidate = validate(JSON.parse(await file.text())); setPlaying(false); state = candidate; syncControls(); persist(); notice('Session restored at the saved tick.'); await refresh(); } catch (e) { notice(`Import rejected: ${e.message}`); } finally { $('import').value = ''; } });
  $('sources-open').addEventListener('click', async () => { $('sources-dialog').showModal(); if (sourcesLoaded) return; try { const response = await fetch('/sources.json'); if (!response.ok) throw new Error('Source inventory is unavailable.'); const registry = await response.json(); for (const item of registry.sources.filter(s => ['V01', 'V02', 'V04', 'V09'].includes(s.id))) { const section = document.createElement('section'); section.className = 'source-item'; for (const [tag, text] of [['span', `${item.id} · ${item.evidence_kind}`], ['h3', item.title_original], ['p', `${item.date_display} · ${item.institution}`], ['p', item.notes[0]]]) { const el = document.createElement(tag); el.textContent = text; section.appendChild(el); } const link = document.createElement('a'); link.href = item.url; link.target = '_blank'; link.rel = 'noopener noreferrer'; link.textContent = 'Open source record →'; section.appendChild(link); $('source-list').appendChild(section); } sourcesLoaded = true; } catch (e) { notice(e.message); } });
  $('sources-close').addEventListener('click', () => $('sources-dialog').close());
  window.addEventListener('pagehide', persist);
  setInterval(() => { if (!playing) return; const next = currentJD({ ...state, tick: state.tick + 1 }); if (!finite(next, minJD, maxJD - 1e-8)) { setPlaying(false); notice('Reached the supported date boundary.'); return; } state.tick += 1; refresh(); }, 200);
  syncControls(); refresh();
})();
