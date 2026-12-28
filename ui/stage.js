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
function photo(d) {
  const key = /^[a-f0-9]{64}$/.test(d.photo) ? d.photo : '';
  return page(
    key
      ? `<img src="/portrait/${key}" class="portrait" alt=""><section><h2>Кто здесь с кем?</h2>${d.answer ? `<h3 class="answerText">${escapeText(d.answer)}</h3>` : `<p>Назовите коллегу и знаменитость.</p>`}</section>`
      : '<h2>Угадай коллегу</h2>',
    d.total ? 'Портрет ' + number(d.number) + ' / ' + number(d.total) : 'AveCorp',
    d.time || d.players.join(' · ') || (d.mobile && !d.answer ? 'Ответов · ' + d.received : 'Угадай коллегу'),
  );
}
function market(d) {
  const pos = (d.lot % 2) * 100 + '% ' + (Math.floor(d.lot / 2) % 2) * 100 + '%';
  const picture = safeImg(d.image)
    ? `<img class="product" src="/products/${d.image}.webp" alt="">`
    : `<div class="atlas" style="background-image:url(/art/goods${1 + Math.floor(d.lot / 4)}.webp);background-position:${pos}"></div>`;
  return page(
    `<div class="item">${picture}<small>${safeImg(d.image) ? 'Фото из карточки' : 'Иллюстрация товара'} · ${escapeText(d.market)}</small></div>
    <section><h2>${escapeText(d.title)}</h2><p>${escapeText(d.detail)}</p>
    ${
      d.result
        ? `<h3 class="price">${d.result.price.toLocaleString('ru-RU')} ₽</h3><div class="winners">${d.result.winners.map(escapeText).join(', ')} · +1</div>`
        : `<h3>${d.hint ? escapeText(d.hint) : 'Сколько это стоит?'}</h3>`
    }</section>`,
    'Товар ' + number(d.lot + 1) + ' / ' + number(d.count),
    d.result ? 'Угадай цену' : d.received + ' из ' + d.total + ' ответили',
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
function word(d) {
  return page(
    `<section><img src="/art/mic.webp" class="micro" alt=""><h2>${escapeText(d.title)}</h2></section>
  <section>${
    d.words.length
      ? `<h3>Нельзя говорить</h3><ol>${d.words.map((s, i) => `<li class="${d.broken === i ? 'breach' : ''}">${escapeText(s)}</li>`).join('')}</ol>`
      : `<h3>Назовите пять ассоциаций</h3><p>Какие слова сильнее всего помешают объяснить это понятие, если их запретить?</p>`
  }</section>`,
    'Запрещённое слово',
    d.time || d.players.join(' · ') || (d.mobile && !d.words.length ? 'Предложений · ' + d.received : ''),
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
  cap.textContent = d.caption;
  if (!animate || previous?.face !== d.face)
    MoodFace.show(stage.querySelector('.faceStage'), d.face, animate && d.fx);
  stage.querySelector('.bar span').style.transform = d.progress;
  const note = { done: 'Браво!', ready: 'Готовы?', paused: 'Пауза', playing: d.seconds }[d.status];
  stage.querySelector('.strip strong').textContent = [d.players.join(', '), note].filter(Boolean).join(' · ');
}
function scores(d) {
  clearInterval(cycle);
  tick = 0;
  const paint = () => {
    const slice = d.leaders.slice(tick, tick + 6);
    stage.innerHTML = page(
      `<section class="leaders"><h2>Счёт</h2>${slice.map((r, i) => `<div><small>${number(1 + d.leaders.findIndex((p) => p.score === r.score))}</small><span>${escapeText(r.name)}</span><strong>${r.score}</strong></div>`).join('')}</section>`,
      'AveCorp',
      d.leaders.length > 6
        ? tick + 1 + '–' + (tick + slice.length) + ' из ' + d.leaders.length
        : 'После смены',
    );
    tick = tick + 6 >= d.leaders.length ? 0 : tick + 6;
  };
  paint();
  if (d.leaders.length > 6) cycle = setInterval(paint, 7000);
}
function fit() {
  for (const node of stage.querySelectorAll(
    '.lines p,.winners,.actor h3,.tabooStage li,.scene section:not(.lines):not(.actor) h2',
  )) {
    node.style.removeProperty('font-size');
    let fs = parseFloat(getComputedStyle(node).fontSize);
    while (fs > 13 && (node.scrollHeight > node.clientHeight + 1 || node.scrollWidth > node.clientWidth + 1))
      node.style.fontSize = --fs + 'px';
  }
}
window.present = (d) => {
  const same = previous?.scene === d.scene;
  document.body.classList.toggle('still', d.fx === false);
  if (same && d.scene === 'mood' && d.script === previous.script) {
    animateMood(d, true);
    previous = d;
    fit();
    return;
  }
  if (
    same &&
    d.scene === 'price' &&
    previous.lot === d.lot &&
    !d.result &&
    !previous.result &&
    d.hint === previous.hint
  ) {
    stage.querySelector('.strip strong').textContent = d.received + ' из ' + d.total + ' ответили';
    previous = d;
    return;
  }
  clearInterval(cycle);
  MoodFace.stop();
  if (same && d.scene === 'pitch' && d.card && d.card === previous.card) {
    stage.querySelector('.strip strong').textContent = [d.speaker, d.time].filter(Boolean).join(' · ');
    previous = d;
    return;
  }
  stage.className = d.scene + 'Stage';
  switch (d.scene) {
    case 'qr':
      stage.innerHTML = page(
        `<section><h2>Играем с телефона</h2><p>Подключитесь к общей сети Wi-Fi, наведите камеру на код и введите имя из списка ведущего.</p></section><div class="join">${d.qr}</div>`,
        'AveCorp',
        'Сканируйте камерой',
      );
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
      scores(d);
      break;
    default:
      stage.innerHTML = page(
        `<section><h1>${d.scene === 'pause' ? 'Пере<em>рыв</em>' : 'После <em>смены</em>'}</h1>${d.players.length ? `<h3>${d.players.map(escapeText).join(' · ')}</h3>` : ''}</section><div class="coverArt"></div>`,
        'AveCorp',
        d.mobile ? 'Можно отвечать с телефона' : '',
      );
  }
  previous = d;
  fit();
};
window.addEventListener('resize', fit);
window.addEventListener('load', () => document.fonts.ready.then(fit));
