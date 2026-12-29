'use strict';
const stage = document.getElementById('stage');
const escapeText = (value) =>
  String(value ?? '').replace(
    /[<>&"']/g,
    (x) => ({ '<': '&lt;', '>': '&gt;', '&': '&amp;', '"': '&quot;', "'": '&#39;' })[x],
  );
const number = (n) => String(n).padStart(2, '0');
let previous = null,
  cycle,
  tick = 0;
const line = (a, b) =>
  `<div class="strip"><span>${escapeText(a)}</span><strong>${escapeText(b)}</strong></div>`;
const page = (content, left, right) => `<div class="scene">${content}</div>${line(left, right)}`;
const safeImg = (n) => Number.isSafeInteger(n) && n >= 0;
const note = (text) => {
  const node = stage.querySelector('.strip strong');
  if (node.textContent !== text) node.textContent = text;
};
const qrNote = (d) =>
  Number.isSafeInteger(d.joined) && d.joined > 0
    ? 'В игре с телефона · ' + d.joined
    : 'Оставьте страницу открытой';
function invitation(d) {
  return page(
    `<section><h2>Играем <em>с телефона</em></h2>
    <ol><li>${d.online ? 'Подойдёт мобильный интернет' : 'Общая сеть Wi-Fi с ведущим'}</li>
    <li>Наведите камеру на QR-код</li>
    <li>Введите имя и войдите</li></ol></section>
    <div class="join" role="img" aria-label="QR-код для входа в игру">${d.qr}</div>`,
    'AveCorp',
    qrNote(d),
  );
}
const photoNote = (d) =>
  d.time || d.players.join(' · ') || (d.mobile && !d.answer ? 'Ответов · ' + d.received : 'Угадай коллегу');
const photoCue = (d) =>
  d.answer
    ? `<h3 class="answerText">${escapeText(d.answer)}</h3>`
    : '<p>Назовите коллегу и знаменитость.</p>';
function photo(d) {
  const key = /^[a-f0-9]{64}$/.test(d.photo) ? d.photo : '';
  return page(
    key
      ? `<img src="/portrait/${key}" class="portrait" alt=""><section><h2>Кто здесь с кем?</h2><div class="cue" aria-live="polite">${photoCue(d)}</div></section>`
      : '<h2>Угадай коллегу</h2>',
    d.total ? 'Портрет ' + number(d.number) + ' / ' + number(d.total) : 'AveCorp',
    photoNote(d),
  );
}
const marketNote = (d) =>
  d.result || !d.total ? 'Угадай цену' : 'Ответы · ' + d.received + ' из ' + d.total;
const marketCue = (d) =>
  d.result
    ? `<h3 class="price">${d.result.price.toLocaleString('ru-RU')} ₽</h3><div class="winners">${d.result.winners.map(escapeText).join(', ')} · +1</div>`
    : `<h3>${d.hint ? escapeText(d.hint) : 'Сколько это стоит?'}</h3>`;
function market(d) {
  const pos = (d.lot % 2) * 100 + '% ' + (Math.floor(d.lot / 2) % 2) * 100 + '%';
  const picture = safeImg(d.image)
    ? `<img class="product" src="/products/${d.image}.webp" alt="">`
    : `<div class="atlas" style="background-image:url(/art/goods${1 + Math.floor(d.lot / 4)}.webp);background-position:${pos}"></div>`;
  return page(
    `<div class="item">${picture}<small>${safeImg(d.image) ? 'Фото из карточки' : 'Иллюстрация товара'} · ${escapeText(d.market)}</small></div>
    <section><h2>${escapeText(d.title)}</h2><p>${escapeText(d.detail)}</p>
    <div class="cue" aria-live="polite">${marketCue(d)}</div></section>`,
    'Товар ' + number(d.lot + 1) + ' / ' + number(d.count),
    marketNote(d),
  );
}
function pitch(d) {
  if (d.card && /^[pcj]\d+$/.test(d.card))
    return `<div class="screen">${window.renderCard(d.card)}</div>${line(d.slide + ' / ' + d.length, [d.speaker, d.time].filter(Boolean).join(' · '))}`;
  return page(
    `<section class="centered"><h2>${d.slide ? 'План защищён!' : escapeText(d.topic)}</h2><p>${escapeText(d.slide ? d.players.join(' · ') : d.prompt)}</p></section>`,
    'Презентация вслепую',
    d.slide ? 'Финал' : d.players.join(' · '),
  );
}
const wordNote = (d) =>
  d.time || d.players.join(' · ') || (d.mobile && !d.words.length ? 'Предложений · ' + d.received : '');
function word(d) {
  return page(
    `<section><img src="/art/mic.webp" class="micro" alt=""><h2>${escapeText(d.title)}</h2></section>
  <section>${
    d.words.length
      ? `<h3>Нельзя говорить</h3><ol>${d.words.map((s, i) => `<li class="${d.broken === i ? 'breach' : ''}">${escapeText(s)}</li>`).join('')}</ol>`
      : `<h3>Назовите пять ассоциаций</h3><p>Какие слова сильнее всего помешают объяснить это понятие, если их запретить?</p>`
  }</section>`,
    'Запрещённое слово',
    wordNote(d),
  );
}
function mood(d) {
  return page(
    `<section class="actor"><div class="faceStage"></div><h3 id="caption"></h3><div class="bar"><span></span></div></section>
  <section class="lines"><h2>${escapeText(d.title)}</h2><p>${escapeText(d.script)}</p></section>`,
    'Чужие эмоции',
    '',
  );
}
function animateMood(d, animate) {
  const cap = stage.querySelector('#caption');
  if (cap.textContent !== d.caption) {
    cap.textContent = d.caption;
    if (animate) fit(cap);
  }
  if (!animate || previous?.face !== d.face)
    MoodFace.show(stage.querySelector('.faceStage'), d.face, animate && d.fx);
  const bar = stage.querySelector('.bar span');
  bar.classList.toggle('running', animate && d.status === 'playing' && previous.face === d.face);
  bar.style.transform = d.progress;
  const label = { done: 'Браво!', ready: 'Готовы?', paused: 'Пауза', playing: d.seconds }[d.status];
  note([d.players.join(', '), label].filter(Boolean).join(' · '));
}
function scores({ leaders }) {
  if (tick >= leaders.length) tick = 0;
  const rows = leaders.slice(tick, tick + 6).map((player) => {
    const rank = 1 + leaders.findIndex((p) => p.score === player.score);
    return `<div class="${rank === 1 ? 'first' : ''}"><small>${number(rank)}</small><span>${escapeText(player.name)}</span><strong>${escapeText(player.score)}</strong></div>`;
  });
  stage.innerHTML = page(
    `<section class="leaders"><h2>Счёт</h2>${rows.join('') || '<p>Ждём участников</p>'}</section>`,
    'AveCorp',
    leaders.length > 6
      ? tick + 1 + '–' + (tick + rows.length) + ' из ' + leaders.length
      : 'После смены',
  );
}
function fit(node) {
  const overflow = () =>
    node.scrollHeight > node.clientHeight + 1 || node.scrollWidth > node.clientWidth + 1;
  node.style.removeProperty('font-size');
  if (!overflow()) return;
  let high = Math.ceil(parseFloat(getComputedStyle(node).fontSize));
  let low = Math.min(12, high);
  while (high - low > 1) {
    const middle = Math.floor((high + low) / 2);
    node.style.fontSize = middle + 'px';
    if (overflow()) high = middle;
    else low = middle;
  }
  node.style.fontSize = low + 'px';
}
function fitScene() {
  if (stage.classList.contains('qrStage')) return;
  stage.querySelectorAll(
    '.lines p,.winners,.actor h3,.answerText,.tabooStage li,.scene section:not(.lines):not(.actor) h2',
  ).forEach(fit);
}
function reveal(content) {
  const target = stage.querySelector('.cue');
  if (!target) return;
  target.innerHTML = content;
  target.querySelectorAll('.answerText,.winners').forEach(fit);
}
// Timers, new registrations and responses must never remount the artwork or restart its animation.
function update(d) {
  switch (d.scene) {
    case 'qr':
      if (previous.qr !== d.qr || previous.online !== d.online) return false;
      note(qrNote(d));
      break;
    case 'mood':
      if (previous.script !== d.script || previous.title !== d.title) return false;
      animateMood(d, true);
      break;
    case 'price':
      if (previous.lot !== d.lot) return false;
      if (d.hint !== previous.hint || JSON.stringify(d.result) !== JSON.stringify(previous.result))
        reveal(marketCue(d));
      note(marketNote(d));
      break;
    case 'photo':
      if (previous.photo !== d.photo || previous.number !== d.number || previous.total !== d.total)
        return false;
      if (previous.answer !== d.answer) reveal(photoCue(d));
      note(photoNote(d));
      break;
    case 'taboo':
      if (previous.title !== d.title || JSON.stringify(previous.words) !== JSON.stringify(d.words))
        return false;
      if (previous.broken !== d.broken)
        stage.querySelectorAll('li').forEach((li, i) => li.classList.toggle('breach', d.broken === i));
      note(wordNote(d));
      break;
    case 'pitch':
      if (!d.card || previous.card !== d.card || previous.slide !== d.slide || previous.length !== d.length)
        return false;
      note([d.speaker, d.time].filter(Boolean).join(' · '));
      break;
    case 'scores':
      if (JSON.stringify(previous.leaders) !== JSON.stringify(d.leaders)) scores(d);
      break;
    default:
      return false;
  }
  return true;
}
window.present = (d) => {
  document.body.classList.toggle('still', d.fx === false);
  if (previous?.scene === d.scene && update(d)) {
    previous = d;
    return;
  }
  clearInterval(cycle);
  MoodFace.stop();
  stage.className = d.scene + 'Stage';
  switch (d.scene) {
    case 'qr':
      stage.innerHTML = invitation(d);
      break;
    case 'price':
      stage.innerHTML = market(d);
      break;
    case 'taboo':
      stage.innerHTML = word(d);
      break;
    case 'photo':
      stage.innerHTML = photo(d);
      break;
    case 'pitch':
      stage.innerHTML = pitch(d);
      break;
    case 'mood':
      stage.innerHTML = mood(d);
      animateMood(d, false);
      break;
    case 'scores':
      tick = 0;
      scores(d);
      cycle = setInterval(() => {
        if (previous.leaders.length <= 6) return;
        tick += 6;
        scores(previous);
      }, 7000);
      break;
    default:
      stage.innerHTML = page(
        `<section><h1>${d.scene === 'pause' ? 'Пере<em>рыв</em>' : 'После <em>смены</em>'}</h1>${d.players.length ? `<h3>${d.players.map(escapeText).join(' · ')}</h3>` : ''}</section><div class="coverArt"></div>`,
        'AveCorp',
        d.mobile ? 'Можно отвечать с телефона' : '',
      );
  }
  previous = d;
  fitScene();
};
window.addEventListener('resize', fitScene);
document.fonts.addEventListener('loadingdone', fitScene);
