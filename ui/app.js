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
  edit: 'M4 16 17 3l4 4-13 13-5 1zM14 6l4 4',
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
  if (!phone) return;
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
    quiz: 'Вопросы',
    pitch: 'Презентация вслепую',
    scores: 'Итоги',
    pause: 'Антракт',
  };
  header.innerHTML =
    (mode() === 'home'
      ? `<div class="brand">${ic('spark')}AveCorp</div>`
      : b('home', 'Меню', 'back', 'flat') + `<div class="crumb">${title[mode()] || ''}</div>`) +
    `<nav>${b('guests', active().length ? plural(active().length, 'участник', 'участника', 'участников') : 'Добавить участников', 'people', 'flat')}
    ${b('scores', 'Счёт', 'trophy', 'flat')}${ib('phone', 'Подключить телефоны', 'qr', phone ? 'lit' : '')}
    ${ib('settings', 'Настройки', 'gear', update ? 'available' : '')}${ib('full', 'Во весь экран · F11', full ? 'shrink' : 'full')}</nav>`;
}
const want = () => b('pick', 'Хочу ответить<span class="badge"></span>', 'hand', 'hand');
const dice = () => b('draw', inPitch() ? 'Выбрать четверых' : 'Выбрать игрока', 'shuffle', 'draw');
function home() {
  const row = (id, i, label, info) =>
    `<button class="menuRow" data-a="${id}"><small>${i}</small><strong>${label}</strong><span>${info}</span>${ic('arrow')}</button>`;
  main.innerHTML = `<div class="coverArt"></div><div class="program">
    <h1>После <em>смены</em></h1>
    <div class="menu">
      ${row('photo', '01', 'Угадай коллегу', S.photos.length ? plural(S.photos.length, 'портрет', 'портрета', 'портретов') : 'Загрузить фото')}
      ${row('pitch', '02', 'Презентация вслепую', '5 тем')}
      ${row('quiz', '03', 'Вопросы', plural(S.questions.length, 'вопрос', 'вопроса', 'вопросов'))}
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
function qa() {
  const photo = mode() === 'photo',
    index = photo ? S.photo : S.quiz,
    total = photo ? S.photos.length : S.questions.length;
  if (!total) {
    main.innerHTML = `<section class="center"><h2>Портреты коллег</h2><p>Выберите папку с изображениями PNG, JPG или WebP.<br>Файлы останутся на этом компьютере.</p>${b('folder', 'Выбрать папку', 'folder', 'primary')}</section>`;
    foot.innerHTML = b('home', 'В меню', 'back');
    return;
  }
  const p = S.photos[index],
    question = photo ? 'Кто здесь с кем?' : S.questions[index][0],
    solution = photo ? answer(p) : S.questions[index][1];
  main.innerHTML = `<div class="qa ${photo ? 'portrait' : ''}">
    ${photo ? `<img class="face" alt="Загаданный портрет" src="/portrait/${p.key}">` : ''}
    <section class="question"><div class="counter">${photo ? 'Портрет' : 'Вопрос'} ${pad(index + 1)} <span>из ${pad(total)}</span></div>
    <h2 class="${question.length > 102 ? 'long' : ''}">${esc(question)}</h2>
    ${revealed ? `<div class="answer">${esc(solution || 'Ведущий объявляет ответ')} </div>` : photo ? '<p>Назовите коллегу и знаменитость.</p>' : ''}
    <div class="row">${revealed ? b('reveal', 'Скрыть ответ', 'eye', 'flat') : b('reveal', 'Показать ответ', 'eye', 'primary')}
    ${ib('timer', 'Таймер на 30 секунд', 'clock')}<strong id="time"></strong></div></section></div>`;
  foot.innerHTML =
    selection() +
    `<div class="row">${index ? ib('prev', 'Назад', 'back') : ''}${b('next', index === total - 1 ? 'Завершить' : 'Дальше', 'arrow', 'reverse')}</div>`;
}
const topics = [
  [
    'Развитие ГК «Ярошенко С. А.»',
    'Склад в Красноярске уже принимает товары, а кондитеры собирают подарки. Как доставить первый новогодний заказ за полярный круг?',
  ],
  [
    'Случайная доработка 1С:ERP 2027',
    'Программист добавил кнопку «Согласовать с котом». Докажите, что за эту функцию стоит брать ежемесячную плату.',
  ],
  [
    'Выборы начальника IT-отдела',
    'Пообещайте избирателям, что принтеры перестанут ломаться по пятницам. Объясните, куда уйдёт бюджет.',
  ],
  [
    'Как заслужить повышение, если ты уже начальник?',
    'Придумайте себе новую должность и убедите руководство, что без неё компания теряет деньги.',
  ],
  [
    'Как начать утро, если ты проснулся на работе?',
    'До планёрки семь минут. Превратите ночёвку в офисе в новую услугу для сотрудников.',
  ],
];
const plots = [
  [
    'Деградация сотрудника после корпоратива',
    'Остаток деловой хватки',
    ['18:00', '20:00', '22:00', '00:00', '02:00'],
    [100, 84, 53, 21, 3],
  ],
  [
    'Вероятность согласования заявки',
    'Шансы получить одобрение',
    ['До еды', 'Завтрак', 'Обед', 'Ужин', 'После еды'],
    [5, 90, 25, 97, 8],
  ],
  [
    'Доверие к кандидату',
    'Поддержка в IT-отделе',
    ['Старт', 'Новый Wi-Fi', 'Премия', 'Сбой сети', 'Перезапуск'],
    [25, 60, 99, 4, 82],
  ],
  ['Занятость начальника', 'Доля дня на совещаниях', ['Пн', 'Вт', 'Ср', 'Чт', 'Пт'], [12, 26, 45, 75, 99]],
  [
    'Готовность к планёрке',
    'Способность говорить связно',
    ['07:53', '07:55', '07:57', '07:59', '08:00'],
    [4, 12, 43, 88, 2],
  ],
];
function plot(i) {
  const [title, label, ticks, values] = plots[i];
  return `<div class="plot"><h2>${title}</h2><p>${label}, %</p>
  <div class="columns">${values.map((v, k) => `<div style="--v:${v}%"><span>${v}%</span><strong>${ticks[k]}</strong></div>`).join('')}</div>
  <small>Шуточные данные</small></div>`;
}
function pitch() {
  const t = S.theme,
    n = S.slide,
    alt = S.alternate && t > 0;
  if (!n) {
    main.innerHTML = `<div class="pitchIntro"><div class="topic"><h2>${topics[t][0]}</h2><p>${topics[t][1]}</p>
    <p class="rules">Четыре человека, по слайду на каждого. Продолжайте мысль предыдущего спикера и защитите общий бизнес-план.</p>
    ${t ? b('alternate', alt ? 'Слайды темы. Сменить на основные' : 'Основные слайды. Сменить на тематические', 'shuffle', 'flat') : ''}</div>
    <div class="topics"><h3>Выберите тему</h3>${topics.map(([title], i) => b('topic', `<small>${pad(i + 1)}</small>${title}`, '', i === t ? 'chosen' : '', `data-i="${i}"`)).join('')}</div></div>`;
    foot.innerHTML = selection() + b('next', 'Начать показ', 'play', 'primary');
  } else if (n === 5) {
    main.innerHTML = `<section class="center"><h2>План защищён!</h2><p>${esc(names().join(' · ') || 'Слово залу. Кто готов инвестировать?')}</p>
      <div class="row">${names().length ? b('point', 'Баллы команде', 'plus', 'primary') : ''}${b('again', 'Другая тема', 'shuffle')}</div></section>`;
    foot.innerHTML = ib('prev', 'Назад', 'back') + b('scores', 'К итогам', 'trophy');
  } else {
    const src = ['', 'penguin', '', 'wc', 'fryer'][n];
    const visual =
      n === 2
        ? plot(alt ? t : 0)
        : alt
          ? `<div class="altPhoto" style="background-image:url(/art/alt${n}.webp);background-position:${((t - 1) % 2) * 100}% ${Math.floor((t - 1) / 2) * 100}%"></div>`
          : `<img class="slide" src="/art/${src}.webp" alt="Слайд ${n}">`;
    main.innerHTML = `<div class="screen">${visual}</div>`;
    foot.innerHTML = `<div class="row">${ib('prev', 'Назад', 'back')}<strong>${n} / 4</strong><span class="speaker">${esc(names()[n - 1] || 'Участник ' + n)}</span></div>
      <div class="row"><strong id="time"></strong>${ib('timer', '30 секунд', 'clock')}${b('next', n === 4 ? 'Финал' : 'Дальше', 'arrow', 'reverse primary')}</div>`;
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
function render() {
  document.body.classList.toggle('still', !S.fx);
  shell.className = mode() + (inPitch() && S.slide > 0 && S.slide < 5 ? ' projecting' : '');
  drawHeader();
  if (mode() === 'home') home();
  if (['photo', 'quiz'].includes(mode())) qa();
  if (mode() === 'pitch') pitch();
  if (mode() === 'scores') scores();
  if (mode() === 'pause') {
    main.innerHTML = `<div class="coverArt"></div><div class="program"><h1>Пере<em>рыв</em></h1><p>Встречаемся здесь через несколько минут.</p></div>`;
    foot.innerHTML = b('home', 'Вернуться', 'back', 'primary') + b('minimize', 'Свернуть AveCorp', 'desk');
  }
  updateHands();
  clockTick();
  if (!S.fx) stopFx();
}

function closePanel() {
  overlay = '';
  panel.close();
}
function openPanel(id, title, content, actions = '') {
  overlay = id;
  panel.innerHTML = `<div class="modalHead"><h2 id="modalTitle">${title}</h2>${ib('close', 'Закрыть', 'close')}</div>
    <div class="modalBody">${content}</div><div id="error" role="alert"></div>${actions ? `<div class="actions">${actions}</div>` : ''}`;
  if (!panel.open) panel.showModal();
}
function guests() {
  const list = S.game.players;
  openPanel(
    'guests',
    'Участники',
    `<p>Вставьте список по одному имени на строку. Если имена совпадают, добавьте инициалы.</p>
    <textarea id="roster" aria-label="Список участников" rows="7" placeholder="По одному имени на строку">${esc(list.map((p) => p.name).join('\n'))}</textarea>
    ${list.length ? `<p>Снимите отметку, если гость отошёл. Его баллы сохранятся.</p><div class="players">${list.map((p, i) => `<label class="person"><input type="checkbox" data-player="${i}" ${p.active ? 'checked' : ''}>${esc(p.name)}<small>${plural(p.turns, 'выход', 'выхода', 'выходов')}</small></label>`).join('')}</div>` : ''}`,
    b('saveGuests', 'Сохранить', 'check', 'primary'),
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
  openPanel(
    'phone',
    'Поднять руку с телефона',
    phone
      ? `<div class="qr">${phone.qr}<p>Сканируйте код в общей сети Wi-Fi. Введите имя из списка и нажмите «Хочу ответить».</p>
     <small>${esc(phone.url)}</small></div>`
      : `<p>Откройте QR-код на общем экране. Гости смогут отправлять заявки, а вы выберете отвечающего из списка.</p>
    <p>Подключите ноутбук и телефоны к одной доверенной сети Wi-Fi. В гостевой сети связь между устройствами может быть закрыта. В этом случае отмечайте поднятые руки вручную.</p>`,
    phone
      ? b('stopPhone', 'Выключить', '', 'flat') + b('pick', 'Заявки', 'hand', 'primary')
      : b('startPhone', 'Показать QR-код', 'qr', 'primary'),
  );
}
function settings() {
  openPanel(
    'settings',
    'Настройки',
    `<div class="settings">
    ${b('answers', `Портреты и ответы<small>${S.photos.length}</small>`, 'photo')}
    ${b('questions', `Вопросы и ответы<small>${S.questions.length}</small>`, 'edit')}
    ${b('fx', `Эффекты<small>${S.fx ? 'Включены' : 'Выключены'}</small>`, 'spark')}
    ${b('phone', `Поднятие руки с телефона<small>${phone ? 'Включено' : 'Выключено'}</small>`, 'qr')}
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
function questionRow([q, a]) {
  return `<div class="qrow"><div><textarea rows="2" maxlength="250" placeholder="Вопрос">${esc(q)}</textarea><textarea rows="2" maxlength="250" placeholder="Ответ">${esc(a)}</textarea></div>${ib('delQ', 'Удалить вопрос', 'minus')}</div>`;
}
function questions() {
  openPanel(
    'questions',
    'Вопросы и ответы',
    `<p>При сохранении викторина начнётся с первого вопроса.</p><div id="items">${S.questions.map(questionRow).join('')}</div>`,
    b('defaultQ', 'Вернуть исходные', '', 'flat') +
      b('addQ', 'Вопрос', 'plus') +
      b('saveQ', 'Сохранить', 'check', 'primary'),
  );
}
function drawScreen() {
  openPanel(
    'draw',
    capacity() === 1 ? 'Отвечает' : 'На сцену выходят',
    `<div class="drawn">${names()
      .map((n) => `<strong>${esc(n)}</strong>`)
      .join('')}</div>`,
    b('undo', 'Отменить', 'reset', 'flat') + b('close', 'Готово', 'check', 'primary'),
  );
  if (S.fx) {
    const box = $('.drawn');
    const chosen = box.innerHTML,
      candidates = active();
    let n = 0;
    const rolling = setInterval(() => {
      if (n++ >= 10 || !box.isConnected) {
        clearInterval(rolling);
        box.innerHTML = chosen;
        box.classList.remove('spinning');
        return;
      }
      box.classList.add('spinning');
      box.textContent = candidates[Math.floor(Math.random() * candidates.length)].name;
    }, 50);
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
  await set('open', { scene });
  closePanel();
  revealed = false;
  clearTimer();
  raisedNames = [];
  render();
}
async function step(dir) {
  if (inPitch()) {
    if (S.slide === 5 && dir === 1) {
      await go('scores');
      return;
    }
    const index = S.slide + dir;
    if (index < 0) return;
    await set('step', { index });
    if (index === 5) confetti();
  } else if (['photo', 'quiz'].includes(mode())) {
    const index = (mode() === 'photo' ? S.photo : S.quiz) + dir;
    const total = mode() === 'photo' ? S.photos.length : S.questions.length;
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
    switch (a) {
      case 'home':
      case 'photo':
      case 'quiz':
      case 'pitch':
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
        guests();
        break;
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
        phones();
        break;
      case 'startPhone':
      case 'stopPhone':
        phone = await rpc('phone', { enabled: a === 'startPhone' });
        raisedNames = [];
        updateHands();
        drawHeader();
        phones();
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
        revealed = !revealed;
        clearTimer();
        render();
        if (revealed) confetti(54);
        break;
      case 'topic':
      case 'alternate':
        await set('topic', {
          theme: a === 'topic' ? i : S.theme,
          alternate: a === 'topic' ? (i === S.theme ? S.alternate : i !== 0) : !S.alternate,
        });
        render();
        break;
      case 'again':
        await set('clear');
        await set('step', { index: 0 });
        raisedNames = [];
        render();
        break;
      case 'timer':
        if (until) clearTimer();
        else until = Date.now() + 30000;
        clockTick();
        break;
      case 'settings':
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
      case 'questions':
        questions();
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
      case 'addQ':
        $('#items').insertAdjacentHTML('beforeend', questionRow(['', '']));
        $('#items .qrow:last-child textarea').focus();
        break;
      case 'delQ':
        el.closest('.qrow').remove();
        break;
      case 'defaultQ':
      case 'saveQ': {
        if (a === 'defaultQ' && !el.dataset.confirm) {
          el.dataset.confirm = 'yes';
          $('#error').textContent = 'Изменённые вопросы будут удалены. Для подтверждения нажмите ещё раз.';
          break;
        }
        const items =
          a === 'defaultQ'
            ? null
            : $$('.qrow').map((row) =>
                Array.from(row.querySelectorAll('textarea')).map((x) => x.value.trim()),
              );
        await set('questions', { items });
        revealed = false;
        closePanel();
        render();
        toast('Вопросы сохранены');
        break;
      }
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
          '<p>Обнулятся баллы и число выходов. Имена, портреты и ваши вопросы сохранятся.</p>',
          b('close', 'Отмена') + b('doReset', 'Начать заново', 'reset', 'primary'),
        );
        break;
      case 'doReset':
        await set('reset');
        raisedNames = [];
        revealed = false;
        clearTimer();
        closePanel();
        render();
        break;
      case 'celebrate':
        confetti(260);
        break;
    }
  } catch (e) {
    report(e);
  } finally {
    busy = false;
  }
}
document.addEventListener('click', (e) => {
  const el = e.target.closest('button[data-a]');
  if (el) void action(el.dataset.a, el);
});
panel.addEventListener('input', (e) => {
  if (e.target.id === 'find') pickList();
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
  if (panel.open) return;
  let cmd = {
    ArrowRight: 'next',
    ArrowLeft: 'prev',
    Escape: mode() === 'home' ? (full ? 'full' : '') : 'home',
  }[e.key];
  if (e.code === 'Space')
    cmd = inPitch() ? 'next' : ['quiz', 'photo'].includes(mode()) ? (revealed ? 'next' : 'reveal') : '';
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
    render();
    setTimeout(() => void checkUpdates(), 1500);
  } catch (e) {
    main.textContent = 'Не удалось загрузить игру. ' + e.message;
  }
})();
