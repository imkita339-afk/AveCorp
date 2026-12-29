'use strict';
const $ = (s) => document.querySelector(s),
  $$ = (s) => Array.from(document.querySelectorAll(s));
const shell = $('#shell'),
  panel = $('#panel'),
  main = $('main'),
  header = $('header'),
  foot = $('footer');
const esc = (s) =>
  String(s ?? '').replace(
    /[<>&"']/g,
    (x) => ({ '<': '&lt;', '>': '&gt;', '&': '&amp;', '"': '&quot;', "'": '&#39;' })[x],
  );
const pad = (x) => String(x).padStart(2, '0');
const icons = {
  globe: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M3 12h18M12 3c-5 5-5 13 0 18M12 3c5 5 5 13 0 18',
  spark: 'M12 1C13.6 9 15 10.4 23 12 15 13.6 13.6 15 12 23 10.4 15 9 13.6 1 12 9 10.4 10.4 9 12 1Z',
  people:
    'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0M17 3.2a4 4 0 0 1 0 7.6M22 21v-2a4 4 0 0 0-3-3.8',
  trophy: 'M6 3h12v5a6 6 0 1 1-12 0V3ZM6 5H2v1q0 5 5 5m11-6h4v1q0 5-5 5m-5 3v4m-5 3h10m-9 0q1-3 4-3t4 3',
  gear: 'M10 3V2h4l.6 2.4 2 .9 2.1-1.1 2.8 3-1.3 2.1.9 2.1 1.4.4v3l-2.2.6-.9 1.8.9 2-2.5 2.2-2.3-1.2-1.5.5-.6 1.3h-3.3l-.8-2.1-2-.9-1.8.9-2.4-2.7 1-2-.7-2-2-.6V9.5l2.4-.7.8-1.8-.9-1.8 2.6-2.4 2 1.2L10 3ZM16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z',
  full: 'M8 3H3v5m13-5h5v5M3 16v5h5m8 0h5v-5',
  shrink: 'M3 8h5V3m8 0v5h5M8 21v-5H3m13 5v-5h5',
  arrow: 'M4 12h16m-7-7 7 7-7 7',
  back: 'M20 12H4m7-7-7 7 7 7',
  close: 'm6 6 12 12M6 18 18 6',
  shuffle: 'M3 6h2q4 0 7 6t7 6h2m-3-3 3 3-3 3M3 18h2q2.5 0 4-3M14 9q2-3 5-3h2m-3-3 3 3-3 3',
  hand: 'M8 12V5a1.5 1.5 0 0 1 3 0v6-8a1.5 1.5 0 0 1 3 0v8-6a1.5 1.5 0 0 1 3 0v7-4a1.5 1.5 0 0 1 3 0v7a7 7 0 0 1-7 7h-1c-3 0-5-2-6-4l-3-5c-1-2 1-3 2-2l3 3v-2',
  qr: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h3v3h4m-7 4h3m4 0v-.3M21 14v.1',
  pause: 'M8 5v14m8-14v14',
  play: 'M6 3v18l15-9z',
  plus: 'M4 12h16m-8-8v16',
  minus: 'M5 12h14',
  check: 'm4 13 5 5L20 6',
  eye: 'M2 12q10-16 20 0-10 16-20 0ZM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z',
  folder: 'M2 6q0-2 2-2h6l3 3h7q2 0 2 2v9q0 2-2 2H4q-2 0-2-2z',
  reset: 'M3 4v6h6M3 10a9 9 0 1 1 1 7',
  down: 'M4 16v4h16v-4M12 3v12m-5-5 5 5 5-5',
  clock: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM12 7v5l3 2',
  photo: 'M3 3h18v18H3zM3 18l6-6 4 4 3-3 5 5M16 8a1 1 0 1 1-2 0 1 1 0 1 1 2 0Z',

  mic: 'M8 6a4 4 0 0 1 8 0v5a4 4 0 1 1-8 0ZM5 10v1a7 7 0 1 0 14 0v-1m-7 8v4m-4 0h8',
  tag: 'M3 4v7l10 10 8-8L11 3H4ZM9 8a1 1 0 1 1-2 0 1 1 0 1 1 2 0Z',
  smile: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM8 14q4 6 8 0M9 8v1m6-1v1',
  ext: 'M14 4h6v6m0-6-10 10M9 4H4v16h16v-5',
  slides: 'M3 4h18v13H3zM12 17v4M8 21h8M7 13v-2m5 2V8m5 5V6',
  desk: 'M3 4h18v13H3zM8 21h8m-4-4v4',
};
const ic = (name) => `<svg aria-hidden="true" viewBox="0 0 24 24"><path d="${icons[name]}"/></svg>`;
const b = (act, label, icon = '', cls = '', attrs = '') =>
  `<button type="button" class="${cls}" data-a="${act}" ${attrs}>${icon ? ic(icon) : ''}${label}</button>`;
const ib = (act, label, icon, cls = '') =>
  b(act, '', icon, 'icon ' + cls, `title="${esc(label)}" aria-label="${esc(label)}"`);
let req = 0,
  callbacks = new Map();
function rpc(cmd, args = {}) {
  return new Promise((resolve, reject) => {
    const id = ++req;
    callbacks.set(id, { resolve, reject });
    window.ipc.postMessage(JSON.stringify({ id, cmd, ...args }));
  });
}
window.receive = (id, r) => {
  const task = callbacks.get(id);
  if (!task) return;
  callbacks.delete(id);
  if (r.error) task.reject(new Error(r.error));
  else task.resolve(r.value);
};
let S,
  revealed = false,
  full = false,
  overlay = '',
  checked = [],
  raisedNames = [],
  phone = null,
  busy = false;
let noticeTimer,
  update = '',
  updateNote = '',
  time = 0,
  until = 0;
const active = () => S.game.players.filter((p) => p.active);
const names = () => S.game.selected;
const player = (n) => S.game.players.find((p) => p.name === n);
const mode = () => S.scene;
const inPitch = () => mode() === 'pitch';
const capacity = () => (inPitch() ? 4 : 1);
const answer = (p) => S.answers[p.key] ?? p.answer;
const set = async (cmd, args) => {
  S = await rpc(cmd, args);
};
const plural = (n, a, b, c) =>
  `${n} ${n % 100 >= 11 && n % 100 <= 14 ? c : n % 10 === 1 ? a : n % 10 >= 2 && n % 10 <= 4 ? b : c}`;
function toast(message) {
  const n = $('#notice');
  n.textContent = message;
  n.className = 'on';
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => (n.className = ''), 3600);
}
function report(err) {
  if (panel.open && $('#error')) $('#error').textContent = err.message;
  else toast(err.message || String(err));
}
window.raised = (n) => {
  if (!phone || mode() === 'price') return;
  const p = active().find((p) => p.name.toLowerCase() === n.toLowerCase().trim());
  if (!p) return;
  if (!raisedNames.includes(p.name)) {
    raisedNames.push(p.name);
    toast(`${p.name} хочет ответить!`);
    updateHands();
    if (overlay === 'pick') pickList();
  }
};
function updateHands() {
  for (const node of $$('.badge')) {
    node.textContent = raisedNames.length || '';
    node.hidden = !raisedNames.length;
  }
}
function drawHeader() {
  const title = {
    photo: 'Угадай коллегу',

    pitch: 'Презентация вслепую',
    price: 'Угадай цену',
    taboo: 'Запрещённое слово',
    mood: 'Чужие эмоции',
    scores: 'Итоги',
    pause: 'Антракт',
  };
  header.innerHTML =
    (mode() === 'home'
      ? `<div class="brand">${ic('spark')}AveCorp</div>`
      : b('home', 'Меню', 'back', 'flat') + `<div class="crumb">${title[mode()] || ''}</div>`) +
    `<nav><div class="guestTools">${b('guests', active().length ? plural(active().length, 'участник', 'участника', 'участников') : 'Участники', 'people', 'flat')}${ib('addGuest', 'Добавить игрока', 'plus', 'addOne')}</div>
    ${b('scores', 'Счёт', 'trophy', 'flat')}${live.controls()}
    ${ib('settings', 'Настройки', 'gear', update ? 'available' : '')}${ib('full', 'Во весь экран · F11', full ? 'shrink' : 'full')}</nav>`;
}
const want = () => b('pick', 'Хочу ответить<span class="badge"></span>', 'hand', 'hand');
const dice = () => b('draw', inPitch() ? 'Выбрать четверых' : 'Выбрать игрока', 'shuffle', 'draw');
function home() {
  const row = (id, icon, label, info) =>
    `<button class="menuRow" data-a="${id}"><i>${ic(icon)}</i><strong>${label}</strong><span>${info}</span>${ic('arrow')}</button>`;
  main.innerHTML = `<div class="coverArt"><div class="shimmer">${ic('spark').repeat(3)}</div></div><div class="program">
    <h1>После <em>смены</em></h1>
    <div class="menu">
      ${row('photo', 'photo', 'Угадай коллегу', S.photos.length ? plural(S.photos.length, 'портрет', 'портрета', 'портретов') : 'Загрузить фото')}
      ${row('pitch', 'slides', 'Презентация вслепую', plural(S.topics.length, 'тема', 'темы', 'тем'))}
      ${row('price', 'tag', 'Угадай цену', plural(S.products.length, 'товар', 'товара', 'товаров'))}
      ${row('taboo', 'mic', 'Запрещённое слово', '5 запретов')}
      ${row('mood', 'smile', 'Чужие эмоции', '8 эмоций')}
    </div></div>`;
  foot.innerHTML =
    (names().length
      ? selection()
      : `<div class="row">${b('draw', 'Жеребьёвка', 'shuffle', 'primary')}${want()}</div>`) +
    `
    <div class="row">${b('break', 'Перерыв', 'pause', 'flat')}${b('minimize', 'Свернуть', 'desk', 'flat')}</div>`;
}
function selection() {
  if (!names().length)
    return `<div class="row">${dice()}${inPitch() ? b('pick', 'Добровольцы<span class="badge"></span>', 'hand') : want()}</div>`;
  return `<div class="row selected"><strong title="${esc(names().join(', '))}">${esc(names().join(', '))}</strong>
    ${b('point', '1 балл', 'plus', 'point')}${ib('undo', 'Отменить выбор', 'reset')}
    ${inPitch() ? '' : ib('clear', 'Засчитать выход и выбрать другого', 'check')}</div>`;
}
function portraits() {
  const index = S.photo,
    total = S.photos.length;
  if (!total) {
    main.innerHTML = `<section class="center"><h2>Портреты коллег</h2><p>Выберите папку с изображениями PNG, JPG или WebP.<br>Файлы останутся на этом компьютере.</p>${b('folder', 'Выбрать папку', 'folder', 'primary')}</section>`;
    foot.innerHTML = b('home', 'В меню', 'back');
    return;
  }
  const p = S.photos[index],
    solution = answer(p);
  main.innerHTML = `<div class="qa portrait">
    <img class="face" alt="Загаданный портрет" src="/portrait/${p.key}">
    <section class="question"><div class="counter">Портрет ${pad(index + 1)} <span>из ${pad(total)}</span></div>
    <h2>Кто здесь с кем?</h2>
    ${revealed ? `<div class="answer">${esc(solution || 'Ведущий объявляет ответ')} </div>` : '<p>Назовите коллегу и знаменитость.</p>'}
    <div class="row">${revealed ? b('reveal', 'Скрыть ответ', 'eye', 'flat') : b('reveal', 'Показать ответ', 'eye', 'primary')}
    ${ib('timer', 'Таймер на 30 секунд', 'clock')}<strong id="time"></strong></div></section></div>`;
  foot.innerHTML =
    selection() +
    `<div class="row">${index ? ib('prev', 'Назад', 'back') : ''}${b('next', index === total - 1 ? 'Завершить' : 'Дальше', 'arrow', 'reverse')}</div>`;
}
function pitch() {
  const current = S.topics[S.theme],
    n = S.slide,
    limit = S.deck.length;
  if (!n) {
    const rounds = S.length / 4;
    const strategy = S.mix
      ? 'Случайный набор из всех тем. В каждой четвёрке есть график.'
      : S.length === 12
        ? 'После восьми слайдов темы появятся четыре случайных.'
        : 'Слайды выбранной темы идут по порядку.';
    main.innerHTML = `<div class="pitchIntro">
      <section class="topic"><h2>${esc(current.title)}</h2><p>${esc(current.prompt)}</p>
      <div class="choices"><span>Слайды</span><div class="choiceRow">${[4, 8, 12].map((size) => b('size', size, '', size === S.length ? 'on' : '', `data-i="${size}" aria-pressed="${size === S.length}"`)).join('')}</div>
      <span>Порядок</span><div class="choiceRow">${['По теме', 'Полный абсурд'].map((l, i) => b('mix', l, '', Number(S.mix) === i ? 'on' : '', `data-i="${i}" aria-pressed="${Number(S.mix) === i}"`)).join('')}</div></div>
      <p class="rules">Четыре спикера выступают по очереди, ${plural(rounds, 'круг', 'круга', 'кругов')}. ${strategy}</p>
      ${S.mix || S.length === 12 ? b('remix', S.mix ? 'Перемешать заново' : 'Заменить последние четыре', 'shuffle', 'flat remix') : ''}
      </section>
      <section class="topics"><h3>Выберите тему</h3><div class="topicList">${S.topics.map(({ title }, i) => b('topic', `<small>${pad(i + 1)}</small>${esc(title)}`, '', i === S.theme ? 'chosen' : '', `data-i="${i}" aria-pressed="${i === S.theme}"`)).join('')}</div></section>
    </div>`;
    $('.topics .chosen').scrollIntoView({ block: 'nearest' });
    foot.innerHTML = selection() + b('next', 'Начать показ', 'play', 'primary');
  } else if (n === limit + 1) {
    main.innerHTML = `<section class="center"><h2>План защищён!</h2><p>${esc(names().join(' · ') || 'Слово залу. Кто готов инвестировать?')}</p>
      <div class="row">${names().length ? b('point', 'Баллы команде', 'plus', 'primary') : ''}${b('again', 'Новый раунд', 'shuffle')}</div></section>`;
    foot.innerHTML = ib('prev', 'Назад', 'back') + b('scores', 'К итогам', 'trophy');
  } else {
    const who = (n - 1) % 4;
    main.innerHTML = `<div class="screen">${window.renderCard(S.deck[n - 1])}</div>`;
    foot.innerHTML = `<div class="row">${ib('prev', 'Назад', 'back')}<strong>${n} / ${limit}</strong><span class="speaker">${esc(names()[who] || 'Участник ' + (who + 1))}</span></div>
      <div class="row">${ib('addGuest', 'Добавить игрока', 'plus', 'addOne')}<strong id="time"></strong>${ib('timer', '30 секунд', 'clock')}${b('next', n === limit ? 'Финал' : 'Дальше', 'arrow', 'reverse primary')}</div>`;
  }
}
function scores() {
  const people = [...S.game.players].sort((a, b) => b.score - a.score || a.turns - b.turns);
  const seen = people.filter((p) => p.turns).length;
  main.innerHTML = `<section class="board"><div class="boardTop"><h2>Счёт</h2><p>Участвовали ${seen} из ${people.length}</p></div>
 ${
   !people.length
     ? b('guests', 'Добавить участников', 'people', 'primary')
     : `<div class="ranking">${people
         .map(
           (
             p,
             i,
           ) => `<div class="rank"><small>${pad(people.findIndex((x) => x.score === p.score) + 1)}</small>
 <strong>${esc(p.name)}</strong><span>${plural(p.turns, 'выход', 'выхода', 'выходов')}</span>
 ${ib('minus', 'Снять балл', 'minus')}<b>${p.score}</b>${ib('plus', 'Добавить балл', 'plus')}</div>`,
         )
         .join('')}</div>`
 }
 </section>`;
  $$('.rank').forEach((el, i) => (el.dataset.i = S.game.players.indexOf(people[i])));
  foot.innerHTML = b('home', 'В меню', 'back') + b('celebrate', 'Аплодисменты', 'spark', 'primary');
}
let lastScene = '';
function render() {
  document.body.classList.toggle('still', !S.fx);
  shell.className = mode() + (inPitch() && S.slide > 0 && S.slide <= S.deck.length ? ' projecting' : '');
  drawHeader();
  if (mode() === 'home') home();
  if (mode() === 'photo') portraits();
  if (mode() === 'pitch') pitch();
  extra.render();
  if (mode() === 'scores') scores();
  if (mode() === 'pause') {
    main.innerHTML = `<div class="coverArt"></div><div class="program"><h1>Пере<em>рыв</em></h1><p>Встречаемся здесь через несколько минут.</p></div>`;
    foot.innerHTML = b('home', 'Вернуться', 'back', 'primary') + b('minimize', 'Свернуть AveCorp', 'desk');
  }
  updateHands();
  clockTick();
  live.sync();
  if (!S.fx) stopFx();
  if (lastScene !== mode() && S.fx && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    main.getAnimations().forEach((a) => a.cancel());
    main.animate(
      [
        { opacity: 0.62, transform: 'translateY(7px)' },
        { opacity: 1, transform: 'none' },
      ],
      { duration: 255, easing: 'cubic-bezier(.16,1,.3,1)' },
    );
  }
  lastScene = mode();
}

function closePanel() {
  overlay = '';
  panel.close();
}
function openPanel(id, title, content, actions = '') {
  extra.pause();
  overlay = id;
  panel.dataset.view = id;
  panel.innerHTML = `<div class="modalHead"><h2 id="modalTitle">${title}</h2>${ib('close', 'Закрыть', 'close')}</div>
    <div class="modalBody">${content}</div><div id="error" role="alert"></div>${actions ? `<div class="actions">${actions}</div>` : ''}`;
  if (!panel.open) panel.showModal();
}
function addGuest() {
  openPanel(
    'addGuest',
    'Новый игрок',
    `<label class="guestEntry" for="guestName">Имя участника</label>
    <input id="guestName" autocomplete="off" placeholder="Например, Саша К." maxlength="64">
    <p class="entryTip">Имя появится в списке сразу. Если есть тёзки, добавьте инициал.</p>`,
    b('close', 'Отмена', '', 'flat') + b('submitGuest', 'Добавить', 'plus', 'primary'),
  );
  $('#guestName').focus();
}
function guestRow(p, i) {
  return `<label class="person"><input type="checkbox" data-player="${i}" ${p.active ? 'checked' : ''}>${esc(p.name)}<small>${plural(p.turns, 'выход', 'выхода', 'выходов')}</small></label>`;
}
// Append only: never interrupt a price or a guest list being edited.
function arrived(game, before = S.game.players.length) {
  S.game = game;
  const added = game.players.slice(before);
  if (!added.length) return;
  drawHeader();
  updateHands();
  extra.growBids();
  if (mode() === 'scores') {
    const top = $('.ranking')?.scrollTop || 0;
    scores();
    if ($('.ranking')) $('.ranking').scrollTop = top;
  }
  if (overlay === 'pick') pickList();
  if (overlay === 'guests') {
    const input = $('#roster');
    const listed = input.value.split('\n').map((n) => n.trim().toLowerCase());
    const append = added.filter((p) => !listed.includes(p.name.toLowerCase())).map((p) => p.name);
    if (append.length)
      input.setRangeText(
        (input.value && !input.value.endsWith('\n') ? '\n' : '') + append.join('\n'),
        input.value.length,
        input.value.length,
        'preserve',
      );
    $('.players').insertAdjacentHTML('beforeend', added.map((p, i) => guestRow(p, i + before)).join(''));
    $('#guestNote').hidden = false;
  }
  const note = added.length === 1 ? `В игре · ${added[0].name}` : `Присоединились · ${added.length}`;
  if (!panel.open) toast(note);
  if ($('#joinedLast')) $('#joinedLast').textContent = note;
  live.sync();
}
function guests() {
  const list = S.game.players;
  openPanel(
    'guests',
    'Участники',
    `<p>Вставьте список по одному имени на строку. Если имена совпадают, добавьте инициалы.</p>
    <textarea id="roster" aria-label="Список участников" rows="7" placeholder="По одному имени на строку">${esc(list.map((p) => p.name).join('\n'))}</textarea>
    <p id="guestNote" ${list.length ? '' : 'hidden'}>Снимите отметку, если гость отошёл. Его баллы сохранятся.</p><div class="players">${list.map(guestRow).join('')}</div>`,
    b('rosterLine', 'Ещё игрок', 'plus', 'flat') + b('saveGuests', 'Сохранить', 'check', 'primary'),
  );
  $('#roster').focus();
}
function picker() {
  if (inPitch() && names().length) {
    closePanel();
    toast('Чтобы заменить команду, сначала отмените выбор.');
    return;
  }
  if (!active().length) {
    guests();
    return;
  }
  checked = [];
  openPanel(
    'pick',
    inPitch() ? 'Кто хочет выступить?' : 'Кто хочет ответить?',
    `<p>${inPitch() ? 'Отметьте до четырёх добровольцев. Остальные места разыграем.' : 'Выберите того, кто поднял руку. Это тоже считается участием.'}</p>
     <input id="find" placeholder="Найти участника" aria-label="Найти участника"><div id="picks"></div>`,
    b('phone', 'Телефоны', 'qr', 'flat') +
      (inPitch() ? b('assemble', 'Собрать команду', 'people', 'primary') : ''),
  );
  pickList();
  $('#find').focus();
}
function pickList() {
  const q = $('#find').value.toLowerCase();
  const top = (n) => raisedNames.includes(n);
  const rows = active()
    .filter((p) => p.name.toLowerCase().includes(q))
    .sort((a, b) => Number(top(b.name)) - Number(top(a.name)));
  $('#picks').innerHTML =
    rows
      .map((p) =>
        b(
          'volunteer',
          `<strong>${esc(p.name)}</strong>${top(p.name) ? '<span>Поднята рука</span>' : ''}<small>${plural(p.turns, 'выход', 'выхода', 'выходов')}</small>`,
          checked.includes(p.name) ? 'check' : top(p.name) ? 'hand' : '',
          checked.includes(p.name) ? 'chosen' : '',
          `data-i="${S.game.players.indexOf(p)}"`,
        ),
      )
      .join('') || '<p>Совпадений нет.</p>';
}
function phones() {
  live.modes();
}
function settings() {
  openPanel(
    'settings',
    'Настройки',
    `<div class="settings">
    ${b('answers', `Портреты и ответы<small>${S.photos.length}</small>`, 'photo')}
    ${b('fx', `Эффекты<small>${S.fx ? 'Включены' : 'Выключены'}</small>`, 'spark')}
    ${b('phone', `Ответы с телефонов<small>${phone ? 'Включено' : 'Выключено'}</small>`, 'qr')}
    ${b('reset', 'Начать вечер заново', 'reset', 'danger')}
    </div>
    <p>Пробел открывает ответ или следующий слайд. Стрелки переключают задания. F11 разворачивает окно, Esc возвращает в меню.</p>
    <div class="update"><b>AveCorp ${S.version}</b>${b(update ? 'install' : 'check', update ? 'Установить ' + esc(update) : 'Проверить обновления', 'down')}</div><small id="status">${esc(updateNote)}</small>`,
  );
}
function answers() {
  openPanel(
    'answers',
    'Портреты и ответы',
    `<p>Ответ виден на сцене только после нажатия кнопки. Если оставить поле пустым, ответ объявляет ведущий.</p>
    ${S.photos.map((p, i) => `<label class="labelPhoto"><img loading="lazy" src="/portrait/${p.key}" alt="${i + 1}"><span>${esc(p.file)}<input maxlength="160" class="key" value="${esc(answer(p))}" placeholder="Коллега + знаменитость"></span></label>`).join('')}`,
    b('folder', 'Папка', 'folder') +
      (S.folder ? b('bundled', 'Встроенные', '', 'flat') : '') +
      (S.photos.length ? b('saveKeys', 'Сохранить', 'check', 'primary') : ''),
  );
}
function drawScreen() {
  openPanel(
    'draw',
    mode() === 'taboo'
      ? 'Объясняет'
      : mode() === 'mood'
        ? 'Читает'
        : capacity() === 1
          ? 'Отвечает'
          : 'На сцену выходят',
    `<div class="drawn">${names()
      .map((n) => `<strong>${esc(n)}</strong>`)
      .join('')}</div>`,
    b('undo', 'Отменить', 'reset', 'flat') + b('close', 'Готово', 'check', 'primary'),
  );
  if (S.fx && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const box = $('.drawn');
    const strip = document.createElement('div');
    strip.className = 'raffleStrip';
    strip.setAttribute('aria-hidden', 'true');
    const players = active();
    const tape = document.createElement('div');
    // Move one short strip on the compositor instead of replacing text on a timer.
    const rolls = Math.min(9, players.length + 3);
    const pool = [...players];
    for (let i = 0; i < rolls; i++) {
      if (!pool.length) pool.push(...players);
      const n = Math.floor(Math.random() * pool.length);
      const line = document.createElement('div');
      line.textContent = pool.splice(n, 1)[0].name;
      tape.append(line);
    }
    strip.append(tape);
    box.append(strip);
    const easing = 'cubic-bezier(.16,1,.3,1)';
    tape.animate([{ transform: 'translateY(0)' }, { transform: 'translateY(-100%)' }], {
      duration: 760,
      easing: 'cubic-bezier(.28,.65,.38,1)',
      fill: 'forwards',
    });
    strip
      .animate([{ opacity: 1, offset: 0 }, { opacity: 1, offset: 0.67 }, { opacity: 0 }], {
        duration: 680,
        fill: 'forwards',
      })
      .finished.then(() => strip.remove())
      .catch(() => strip.remove());
    box.querySelectorAll('strong').forEach((el, i) =>
      el.animate(
        [
          { opacity: 0, transform: 'translateY(15px) scale(.96)' },
          { opacity: 1, transform: 'none' },
        ],
        { duration: 430, delay: 480 + i * 62, easing, fill: 'backwards' },
      ),
    );
  }
}
async function draw(volunteers = []) {
  if (active().length < capacity()) {
    guests();
    $('#error').textContent =
      capacity() > 1 ? 'Для команды нужны четыре активных участника.' : 'Добавьте хотя бы одного участника.';
    return;
  }
  await set('draw', { count: capacity(), volunteers });
  raisedNames = raisedNames.filter((n) => !names().includes(n));
  closePanel();
  render();
  drawScreen();
}
function clearTimer() {
  time = 0;
  until = 0;
}
function clockTick() {
  const clock = $('#time');
  if (until) {
    time = Math.max(0, Math.ceil((until - Date.now()) / 1000));
    if (!time) {
      until = 0;
      toast('Время вышло!');
    }
  }
  if (clock) {
    clock.textContent = time ? `0:${pad(time)}` : '';
    clock.classList.toggle('urgent', time <= 5);
  }
}
setInterval(clockTick, 200);
async function go(scene) {
  await extra.beforeGo(scene);
  await set('open', { scene });
  closePanel();
  revealed = false;
  clearTimer();
  raisedNames = [];
  render();
}
async function step(dir) {
  if (inPitch()) {
    if (S.slide === S.deck.length + 1 && dir === 1) {
      await go('scores');
      return;
    }
    const index = S.slide + dir;
    if (index < 0) return;
    await set('step', { index });
    if (index === S.deck.length + 1) confetti();
  } else if (mode() === 'photo') {
    const index = S.photo + dir;
    const total = S.photos.length;
    if (index < 0 || !total) return;
    if (index >= total) {
      await go('scores');
      confetti();
      return;
    }
    await set('step', { index });
    raisedNames = [];
  } else return;
  revealed = false;
  clearTimer();
  render();
}
async function checkUpdates() {
  if (updateNote === 'Проверка…') return;
  updateNote = 'Проверка…';
  if (overlay === 'settings') $('#status').textContent = updateNote;
  try {
    update = await rpc('check');
    updateNote = update ? 'Обновление готово к загрузке.' : 'У вас актуальная версия.';
  } catch (e) {
    updateNote = e.message;
  }
  drawHeader();
  if (overlay === 'settings') settings();
}
async function action(a, el) {
  if (busy) return;
  busy = true;
  const i = Number(el?.dataset.i);
  const rank = $('.ranking'),
    top = rank?.scrollTop;
  try {
    await live.flush();
    await extra.flush();
    if (await live.act(a, el)) return;
    switch (a) {
      case 'home':
      case 'photo':
      case 'pitch':
      case 'price':
      case 'taboo':
      case 'mood':
      case 'scores':
        await go(a);
        break;
      case 'break':
        await go('pause');
        break;
      case 'minimize':
        await rpc('minimize');
        break;
      case 'close':
        closePanel();
        break;
      case 'full':
        full = await rpc('full');
        drawHeader();
        break;
      case 'guests':
        await extra.saveBids();
        guests();
        break;
      case 'rosterLine': {
        const field = $('#roster');
        if (field.value && !field.value.endsWith('\n')) field.value += '\n';
        field.focus();
        field.setSelectionRange(field.value.length, field.value.length);
        field.scrollTop = field.scrollHeight;
        break;
      }
      case 'addGuest':
        addGuest();
        break;
      case 'submitGuest': {
        const before = S.game.players.length;
        const name = $('#guestName').value;
        await set('addGuest', { name });
        closePanel();
        arrived(S.game, before);
        break;
      }
      case 'saveGuests': {
        const list = $('#roster').value.split('\n');
        const normalized = list.map((n) => n.trim().replace(/\s+/g, ' ').toLowerCase());
        const changes = $$('[data-player]')
          .filter((el) => el.checked !== S.game.players[el.dataset.player].active)
          .map((el) => S.game.players[el.dataset.player].name)
          .filter((n) => normalized.includes(n.toLowerCase()));
        if (
          !el.dataset.confirm &&
          S.game.players.some((p) => !normalized.includes(p.name.toLowerCase()) && (p.turns || p.score))
        ) {
          $('#error').textContent =
            'У удалённых или переименованных гостей исчезнут баллы и выходы. Нажмите ещё раз, чтобы подтвердить.';
          el.dataset.confirm = 1;
          return;
        }
        await set('roster', { names: list });
        for (const name of changes) await set('toggle', { name });
        raisedNames = raisedNames.filter((n) => player(n)?.active);
        closePanel();
        render();
        toast(`В игре ${plural(active().length, 'участник', 'участника', 'участников')}`);
        break;
      }
      case 'draw':
        await draw();
        break;
      case 'clear':
        await set('clear');
        render();
        break;
      case 'undo':
        await set('undo');
        closePanel();
        render();
        toast('Выбор отменён');
        break;
      case 'pick':
        picker();
        break;
      case 'volunteer': {
        const name = S.game.players[i].name;
        if (!inPitch()) {
          await draw([name]);
          break;
        }
        if (checked.includes(name)) checked = checked.filter((n) => n !== name);
        else if (checked.length < 4) checked.push(name);
        else throw Error('В команде четыре места.');
        $('#error').textContent = '';
        pickList();
        break;
      }
      case 'assemble':
        await draw(checked);
        break;
      case 'phone':
        await extra.saveBids();
        phones();
        break;
      case 'startPhone':
      case 'stopPhone':
      case 'startOnline':
        await live.connection(a);
        break;
      case 'point':
      case 'minus':
      case 'plus': {
        const people = a === 'point' ? names() : [S.game.players[el.closest('.rank').dataset.i].name];
        const delta = a === 'minus' ? -1 : 1;
        await set('award', { names: people, delta });
        render();
        if (rank && $('.ranking')) $('.ranking').scrollTop = top;
        if (a === 'point') {
          toast(
            people.length === 1
              ? 'Баллы · ' + people[0] + ' · ' + player(people[0]).score
              : 'По баллу каждому участнику команды',
          );
          confetti();
        }
        break;
      }
      case 'next':
      case 'prev':
        await step(a === 'next' ? 1 : -1);
        break;
      case 'reveal':
        if (!revealed && phone) await live.collect(true);
        revealed = !revealed;
        clearTimer();
        render();
        if (revealed) confetti(54);
        break;
      case 'topic':
      case 'size':
      case 'mix':
      case 'remix':
      case 'again': {
        const theme = a === 'topic' ? i : S.theme;
        const length = a === 'size' ? i : S.length;
        const mix = a === 'mix' ? Boolean(i) : S.mix;
        if (a !== 'again' && a !== 'remix' && S.theme === theme && S.length === length && S.mix === mix)
          break;
        if (a === 'again') {
          await set('clear');
          raisedNames = [];
        }
        const top = $('.topicList')?.scrollTop ?? 0;
        await set('topic', { theme, length, mix });
        render();
        if (a !== 'again') $('.topicList').scrollTop = top;
        if (a === 'remix') toast('Новые слайды готовы');
        break;
      }
      case 'timer':
        if (until) clearTimer();
        else until = Date.now() + 30000;
        clockTick();
        break;
      case 'settings':
        await extra.saveBids();
        settings();
        break;
      case 'fx':
        await set('fx');
        render();
        settings();
        if (S.fx) confetti(30);
        break;
      case 'answers':
        answers();
        break;
      case 'folder':
      case 'bundled':
        await set('folder', { default: a === 'bundled' });
        revealed = false;
        render();
        if (panel.open || S.photos.length) answers();
        break;
      case 'saveKeys':
        await set('answers', { values: $$('.key').map((x) => x.value) });
        revealed = false;
        closePanel();
        render();
        toast('Ответы сохранены');
        break;
      case 'check':
        void checkUpdates();
        break;
      case 'install':
        openPanel(
          'install',
          'Установить обновление?',
          `<p>Версия ${esc(update)} загрузится с GitHub. После установки программа откроется снова. Список гостей и счёт сохранятся.</p>`,
          b('close', 'Позже') + b('confirmInstall', 'Обновить', 'down', 'primary'),
        );
        break;
      case 'confirmInstall':
        el.disabled = true;
        el.textContent = 'Загружаем…';
        try {
          await rpc('install');
        } catch (e) {
          el.disabled = false;
          el.textContent = 'Повторить';
          throw e;
        }
        break;
      case 'reset':
        openPanel(
          'reset',
          'Начать вечер заново?',
          '<p>Обнулятся баллы и число выходов. Имена и портреты с ответами сохранятся.</p>',
          b('close', 'Отмена') + b('doReset', 'Начать заново', 'reset', 'primary'),
        );
        break;
      case 'doReset':
        await set('reset');
        extra.reset();
        live.reset();
        raisedNames = [];
        revealed = false;
        clearTimer();
        closePanel();
        render();
        break;
      default:
        await extra.action(a, el);
        break;
      case 'celebrate':
        confetti(260);
        break;
    }
  } catch (e) {
    report(e);
  } finally {
    busy = false;
    live.sync();
  }
}
document.addEventListener('click', (e) => {
  const el = e.target.closest('button[data-a]');
  if (el && overlay === 'connecting' && el.dataset.a === 'cancelConnect') {
    void rpc('cancelPhone').catch(report);
    return;
  }
  if (el) void action(el.dataset.a, el);
});
panel.addEventListener('input', (e) => {
  if (e.target.id === 'find') pickList();
  if (e.target.id === 'guestName') $('#error').textContent = '';
  if (e.target.id === 'roster') delete $('[data-a="saveGuests"]').dataset.confirm;
});
panel.addEventListener('cancel', (e) => {
  e.preventDefault();
  if (!busy) closePanel();
});
document.addEventListener('keydown', (e) => {
  if (!S || e.altKey || e.ctrlKey || e.metaKey || e.repeat) return;
  if (e.key === 'F11') {
    e.preventDefault();
    void action('full');
    return;
  }
  if (panel.open) {
    if (e.key === 'Enter' && !e.isComposing && e.target.id === 'guestName') {
      e.preventDefault();
      void action('submitGuest');
    }
    return;
  }
  if (e.target.matches?.('input,textarea,select')) {
    if (e.key === 'Escape') {
      e.target.blur();
      e.preventDefault();
    }
    return;
  }
  if (extra.keyboard(e)) return;
  let cmd = {
    ArrowRight: 'next',
    ArrowLeft: 'prev',
    Escape: mode() === 'home' ? (full ? 'full' : '') : 'home',
  }[e.key];
  if (e.code === 'Space')
    cmd = inPitch()
      ? 'next'
      : mode() === 'photo' && S.photos.length > 0
        ? revealed
          ? 'next'
          : 'reveal'
        : '';
  if (cmd) {
    e.preventDefault();
    void action(cmd);
  }
});
let frame;
function stopFx() {
  cancelAnimationFrame(frame);
  const c = $('#fx');
  c.getContext('2d').clearRect(0, 0, c.width, c.height);
}
function confetti(count = 145) {
  if (!S.fx || matchMedia('(prefers-reduced-motion:reduce)').matches) return;
  stopFx();
  const c = $('#fx'),
    w = (c.width = innerWidth),
    h = (c.height = innerHeight),
    x = c.getContext('2d');
  const ps = Array.from({ length: count }, (_, i) => {
    const d = i % 2 ? 1 : -1;
    return {
      x: d > 0 ? 0 : w,
      y: h * 0.76,
      vx: d * (w * 0.002 + Math.random() * w * 0.012),
      vy: -h * (0.011 + Math.random() * 0.016),
      a: Math.random() * 6,
      r: Math.random() * 0.22 - 0.11,
      s: 4 + Math.random() * 6,
      color: ['#e1fa53', '#fff8dc', '#b09cff', '#ffa5e9', '#ffca54'][i % 5],
    };
  });
  const start = performance.now();
  let then = start;
  function paint(now) {
    const dt = Math.max(0.1, Math.min((now - then) / 16, 3));
    then = now;
    x.clearRect(0, 0, w, h);
    x.globalAlpha = Math.min(1, Math.max(0, (2400 - now + start) / 650));
    for (const p of ps) {
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      p.vy += h * 0.00054 * dt;
      p.vx *= Math.pow(0.991, dt);
      p.a += p.r * dt;
      x.save();
      x.fillStyle = p.color;
      x.translate(p.x, p.y);
      x.rotate(p.a);
      x.fillRect(-p.s / 2, -p.s / 2, p.s * 1.6, p.s * Math.cos(p.a));
      x.restore();
    }
    if (now - start < 2400) frame = requestAnimationFrame(paint);
    else stopFx();
  }
  frame = requestAnimationFrame(paint);
}
(async () => {
  try {
    await set('init');
    live.init();
    render();
    setTimeout(() => void checkUpdates(), 1500);
  } catch (e) {
    main.textContent = 'Не удалось загрузить игру. ' + e.message;
  }
})();
