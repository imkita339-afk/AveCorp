'use strict';
// Extra scenes share the same roster, scoreboard and draw controls as the existing games.
const extra = (() => {
  const words = [
    '1С',
    'Утренний будильник',
    'Обеденный перерыв',
    'Пробка на мосту',
    'Зарплата',
    'Больничный',
    'Забытый пароль',
    'Доставка',
    'Опоздание',
    'Отпуск',
    'Общий чат',
    'Планёрка',
    'Сломанный принтер',
    'Сосед с дрелью',
    'Гололёд',
    'Переезд',
    'Понедельник',
    'Работа из дома',
    'Потерянный носок',
    'Первый снег',
    'Севший телефон',
    'Новогодний корпоратив',
    'Очередь на кассе',
    'Последний кусок пиццы',
  ];
  const faces = [
    'Как человек, выигравший миллион',
    'Как обиженный ребёнок',
    'Как подозреваемый на допросе',
    'Как тренер после разгромного поражения',
    'Будто влюбились с первого взгляда',
    'В офисе опять разогрели рыбу',
    'Вы были правы, а весь отдел ошибался',
    'Вы забыли выключить микрофон',
  ];
  const readings = [
    [
      'Подключение принтера',
      'Поставьте принтер на ровную поверхность рядом с компьютером. Снимите защитную плёнку с корпуса и откройте лоток для бумаги. Возьмите небольшую стопку чистых листов. Расправьте края и придвиньте боковые направляющие. Подключите кабель питания и нажмите круглую кнопку на передней панели. Дождитесь, пока зелёный индикатор перестанет мигать. Откройте настройки компьютера и выберите раздел «Принтеры и сканеры». Найдите в списке нужную модель. Нажмите «Добавить устройство», распечатайте пробную страницу и проверьте, все ли строки видны на листе.',
    ],
    [
      'Приём посылки',
      'Для получения посылки подойдите к стойке выдачи. Откройте приложение и выберите раздел с заказами. Покажите сотруднику код с экрана телефона. Если яркость экрана слишком низкая, увеличьте её в настройках. Дождитесь, пока сотрудник принесёт коробку со склада. Сверьте номер на этикетке с номером в приложении. Осмотрите коробку со всех сторон. Убедитесь, что на ней нет вмятин и следов влаги. Снимите упаковочную ленту, проверьте содержимое и заберите посылку. Картон можно оставить в контейнере у выхода.',
    ],
    [
      'Замена воды в кулере',
      'Убедитесь, что в пустой бутыли не осталось воды. Придерживая корпус кулера одной рукой, второй рукой снимите бутыль с приёмника. Поставьте её в специально отведённое место. С новой бутыли снимите защитную плёнку и бумажную наклейку. Протрите горлышко чистой салфеткой. Возьмите бутыль двумя руками, переверните её и аккуратно установите в приёмник. Подождите, пока со дна перестанут подниматься пузырьки воздуха. Подставьте стакан под кран и нажмите на рычаг. Убедитесь, что вода поступает равномерно.',
    ],
    [
      'Бронирование переговорной',
      'Откройте рабочий календарь и выберите дату встречи. Укажите время начала и предполагаемую продолжительность совещания. Введите название мероприятия в верхнюю строку. В поле «Участники» добавьте адреса коллег. Откройте список свободных помещений и выберите комнату с подходящим количеством стульев. Если в помещении нужен проектор, поставьте отметку в соответствующей строке. Проверьте расписание приглашённых сотрудников. При необходимости перенесите начало встречи на более позднее время. Нажмите «Отправить» и дождитесь подтверждения о бронировании помещения.',
    ],
    [
      'Стирка постельного белья',
      'Разделите бельё по цвету и типу ткани. Выверните наволочки и пододеяльники наизнанку. Застегните молнии и пуговицы. Откройте дверцу стиральной машины и равномерно распределите бельё в барабане. Убедитесь, что между дверцей и уплотнителем ничего не осталось. Отмерьте необходимое количество стирального порошка и засыпьте его в отсек для основной стирки. Выберите программу, указанную на ярлыке изделия. Нажмите кнопку запуска. После окончания программы дождитесь разблокировки дверцы и достаньте бельё из барабана.',
    ],
    [
      'Закрытие офиса',
      'Перед уходом с рабочего места сохраните открытые документы. Завершите работу с программами и выключите компьютер. Уберите со стола кружки и пустые бутылки. Проверьте, плотно ли закрыты окна в вашем кабинете. Выключите настольные лампы и кондиционер. Если вы уходите последним, убедитесь, что в переговорной и на кухне никого не осталось. Возьмите личные вещи и пропуск. Погасите свет в коридоре, закройте входную дверь на ключ и передайте ключ дежурному на первом этаже.',
    ],
  ];
  const rub = (n) => n.toLocaleString('ru-RU') + ' ₽';
  const reduce = () => !S.fx || matchMedia('(prefers-reduced-motion: reduce)').matches;
  const row = (html) => `<div class="row">${html}</div>`;
  const disabled = (flag) => (flag ? 'disabled' : '');
  function playerBar() {
    if (!names().length) return row(dice() + b('pick', 'Добровольцы<span class="badge"></span>', 'hand'));
    return selection();
  }
  function bidRow(pl, k) {
    return `<label class="bidRow"><span>${esc(pl.name)}</span><input aria-label="Цена · ${esc(pl.name)}" data-bid="${k}" inputmode="numeric" autocomplete="off" maxlength="12" placeholder="—" value="${Object.hasOwn(S.bids, pl.name) ? S.bids[pl.name] : ''}"><b>₽</b></label>`;
  }
  function growBids() {
    if (mode() !== 'price' || S.settled) return;
    const list = $('.bidList');
    if (!list) return prices();
    const roster = active();
    for (let i = list.children.length; i < roster.length; i++)
      list.insertAdjacentHTML('beforeend', bidRow(roster[i], i));
    $('#bidCount').textContent =
      $$('[data-bid]').filter((n) => n.value.trim()).length + ' из ' + roster.length;
  }
  function prices() {
    const i = S.lot,
      p = S.products[i],
      done = S.settled;
    const bids = Object.entries(S.bids),
      roster = active(),
      total = roster.length;
    const pos = (i % 2) * 100 + '% ' + (Math.floor(i / 2) % 2) * 100 + '%';
    let body;
    if (done) {
      const diff = (n) => Math.abs(p.price - n);
      bids.sort((a, b) => diff(a[1]) - diff(b[1]));
      body = `<div class="realPrice">${rub(p.price)}</div>
       <div class="winners">${ic('trophy')}<strong>${S.winners.map(esc).join(', ')} · +1 ${S.winners.length > 1 ? 'каждому' : 'балл'}</strong></div>
       <div class="bidList results">${bids.map(([name, v]) => `<div class="bidResult ${S.winners.includes(name) ? 'best' : ''}"><span>${esc(name)}</span><b>${rub(v)}</b><small>${v === p.price ? 'Точно!' : 'Разница ' + rub(diff(v))}</small></div>`).join('')}</div>`;
    } else if (!total) {
      body = `<p>Каждый называет свою цену в рублях. Ближайший ответ приносит балл. При ничьей балл получит каждый из победителей.</p><div>${b('guests', 'Добавить участников', 'people', 'primary')}</div>`;
    } else {
      body = `<div class="bidCount"><strong>Цена в рублях</strong><small id="bidCount">${bids.length} из ${total}</small></div>
      <div class="bidList">${roster.map(bidRow).join('')}</div>`;
    }
    main.innerHTML = `<div class="marketScene">
      <figure>${p.image != null ? `<img class="goods wbPhoto" alt="${esc(p.title)}" src="/products/${p.image}.webp">` : `<div class="goods" role="img" aria-label="${esc(p.title)}" style="background-image:url(/art/goods${1 + Math.floor(i / 4)}.webp);background-position:${pos}"></div>`}
        <figcaption>${p.image != null ? 'Фото из карточки' : 'Иллюстрация товара'} · ${esc(p.market)}${p.image == null ? b('wildberries', 'К Wildberries', 'arrow', 'flat wbStart reverse') : ''}</figcaption></figure>
      <section><h2>${esc(p.title)}</h2><p>${esc(p.detail)}</p>${!done ? `<p id="lotHint" ${live.hint() === i ? '' : 'hidden'}>${esc(p.hint)}</p>` : ''}${body}</section></div>`;
    foot.innerHTML =
      row(
        b('lots', `Товар ${pad(i + 1)} / ${pad(S.products.length)}`, 'tag', 'flat') +
          (!done && p.hint ? b('hint', live.hint() === i ? 'Скрыть' : 'Подсказка', 'eye', 'flat') : '') +
          (done ? b('source', 'Открыть товар', 'ext', 'flat') : b('skip', 'Пропустить', 'arrow', 'flat')),
      ) +
      (done
        ? b(
            'nextLot',
            i === S.products.length - 1 ? 'С первого товара' : 'Дальше',
            'arrow',
            'primary reverse',
          )
        : total
          ? row(b('settle', 'Открыть цену', 'eye', 'primary', disabled(!bids.length)))
          : '');
  }
  function readBids() {
    const entries = [],
      people = active();
    for (const input of $$('[data-bid]')) {
      const s = input.value.replace(/\s/g, '');
      if (!s) continue;
      if (!/^\d{1,9}$/.test(s)) {
        input.focus();
        throw Error('Укажите цену в целых рублях, до 9 цифр.');
      }
      entries.push([people[Number(input.dataset.bid)].name, Number(s)]);
    }
    return Object.fromEntries(entries);
  }
  let pending = Promise.resolve();
  function saveBids() {
    if (mode() !== 'price' || S.settled || !$('[data-bid]')) return pending;
    const values = readBids(),
      index = S.lot;
    pending = pending
      .then(async () => {
        if (mode() !== 'price' || S.settled || S.lot !== index) return;
        if (
          Object.keys(values).length === Object.keys(S.bids).length &&
          Object.entries(values).every(([n, v]) => S.bids[n] === v)
        )
          return;
        await set('bids', { index, values, reveal: false });
      })
      .catch(report);
    return pending;
  }
  async function settle(confirmed) {
    const values = readBids(),
      count = Object.keys(values).length;
    if (!count) throw Error('Введите хотя бы одну цену.');
    if (!confirmed && count < active().length) {
      openPanel(
        'partial',
        'Не все назвали цену',
        `<p>Записано ${count} из ${active().length}. Можно вернуться к вводу или подвести итог по этим ответам.</p>`,
        b('close', 'Вернуться') + b('confirmBids', 'Открыть цену', 'eye', 'primary'),
      );
      return;
    }
    await live.collect(true);
    try {
      await set('bids', { index: S.lot, values: readBids(), reveal: true });
    } catch (err) {
      live.resume();
      throw err;
    }
    closePanel();
    render();
    confetti(165);
  }
  const freshWord = (idx) => ({
    idx,
    target: words[idx],
    bans: Array(5).fill(''),
    playing: false,
    broken: -1,
  });
  let word = freshWord(0);
  const state = () => ({ text: 0, group: 0, stage: 'ready', index: 0, elapsed: 0, anchor: 0 });
  let mood = state(),
    ticker = 0;
  function taboo() {
    const { target, bans, playing, broken } = word;
    const marks = bans
      .map(
        (s, k) =>
          `<button type="button" class="ban ${broken === k ? 'breach' : ''}" data-a="breach" data-i="${k}" aria-pressed="${broken === k}">${ic('close')}<span>${esc(s)}</span></button>`,
      )
      .join('');
    main.innerHTML = `<div class="wordScene ${playing ? 'onAir' : ''}">
      <section class="subject"><h2 class="${target.length > 19 ? 'longWord' : ''}">${esc(target)}</h2>
      ${playing ? '' : `<div class="row">${b('newTarget', 'Другое слово', 'shuffle') + b('custom', 'Своё слово', '', 'flat')}</div>`}
      <p>${playing ? (broken < 0 ? 'Объясняйте, не называя слова из списка.' : 'Прозвучало запрещённое слово!') : 'Придумайте пять слов, без которых будет трудно объяснить это понятие.'}</p>
      </section>
      <section class="bans"><h3>${playing ? 'Нельзя говорить' : 'Ассоциации зала'}</h3>
      ${playing ? marks : bans.map((s, k) => `<label><span>${pad(k + 1)}</span><input data-ban="${k}" maxlength="32" aria-label="Запрет ${k + 1}" placeholder="${k ? 'Ещё одно слово' : 'Первое слово'}" value="${esc(s)}"></label>`).join('')}
      <small id="wordHint">${playing ? 'Нажмите на слово, чтобы отметить нарушение.' : 'Enter переводит к следующему слову.'}</small></section></div>`;
    foot.innerHTML =
      playerBar() +
      row(
        playing
          ? ib('editBans', 'Править запреты', 'gear') +
              ib('timer', 'Таймер на 30 секунд', 'clock') +
              '<strong id="time"></strong>' +
              b('wordNext', 'Новый раунд', 'arrow', 'primary reverse')
          : b('explain', 'Объяснять', 'play', 'primary'),
      );
  }
  function validateBans() {
    const values = word.bans.map((s) => s.trim().replace(/\s+/g, ' '));
    const key = (s) => s.toLowerCase().replaceAll('ё', 'е');
    const invalid = values.findIndex(
      (s, i) => !s || key(s) === key(word.target) || values.slice(0, i).some((t) => key(s) === key(t)),
    );
    if (invalid >= 0) {
      const msg = !values[invalid] ? 'Введите все пять слов.' : 'Назовите разные слова, кроме загаданного.';
      $('#wordHint').textContent = msg;
      $('#wordHint').classList.add('danger');
      $$('[data-ban]')[invalid].focus();
      return;
    }
    word.bans = values;
    word.playing = true;
    word.broken = -1;
    render();
  }
  function nextWord() {
    const previous = word.idx;
    word = freshWord((previous + 1) % words.length);
    clearTimer();
    render();
  }

  function emotion() {
    const ready = mood.stage === 'ready',
      done = mood.stage === 'done',
      playing = mood.stage === 'playing';
    const [title, text] = readings[mood.text];
    main.innerHTML = `<div class="emotionScene">
      <section class="actor">
        <div class="headshot"></div>
        <div class="emotionLine"><b id="moodCaption" aria-live="polite"></b></div>
        <div class="countdown"><span id="partNo"></span><div class="track"><div></div></div><b id="leftSec"></b></div>
      </section>
      <section class="script">
      ${ready ? `<div class="scriptPick">${ib('readPrev', 'Предыдущий текст', 'back')}<h2>${title}</h2>${ib('readNext', 'Следующий текст', 'arrow')}</div>` : `<h2>${title}</h2>`}
      <p class="reading">${text}</p>
      ${ready ? `<div class="scriptTools">${b('group', 'Набор ' + (mood.group + 1) + ' из 2', 'shuffle')}<small>Читайте вслух. Каждые 10 секунд меняйте эмоцию.</small></div>` : done ? `<strong class="finished">Браво! Четыре эмоции за 40 секунд.</strong>` : ''}
      </section></div>`;
    foot.innerHTML =
      playerBar() +
      row(
        ready
          ? b('playMood', 'Начать чтение', 'play', 'primary')
          : done
            ? b('rewindMood', 'Ещё раз', 'reset', 'flat') +
              b('newMood', 'Новый раунд', 'arrow', 'primary reverse')
            : ib('rewindMood', 'К началу', 'reset') +
              b('playMood', playing ? 'Пауза' : 'Продолжить', playing ? 'pause' : 'play', 'primary') +
              ib('jumpMood', 'Следующая эмоция', 'arrow'),
      );
    fitReading();
    updateFace(false);
  }
  function fitReading() {
    const p = $('.reading');
    if (!p) return;
    p.style.removeProperty('font-size');
    let fs = parseFloat(getComputedStyle(p).fontSize);
    while (fs > 16 && p.scrollHeight > p.clientHeight + 1) {
      fs -= 0.5;
      p.style.fontSize = fs + 'px';
    }
  }
  function updateFace(animate) {
    const i = mood.group * 4 + mood.index;
    const caption = $('#moodCaption');
    if (!caption) return;
    caption.textContent = faces[i];
    if (animate && !reduce())
      caption.animate(
        [
          { opacity: 0.42, transform: 'translateY(6px)' },
          { opacity: 1, transform: 'none' },
        ],
        { duration: 380, easing: 'ease-out' },
      );
    MoodFace.show($('.headshot'), i, animate && !reduce());
    $('#partNo').textContent = pad(mood.index + 1) + ' / 04';
    progress(mood.elapsed);
  }
  function progress(elapsed) {
    const seconds = Math.max(0, 10000 - (elapsed - mood.index * 10000));
    $('#leftSec').textContent = Math.ceil(seconds / 1000) + ' с';
    $('.track div').style.transform = 'scaleX(' + seconds / 10000 + ')';
  }
  function elapsed() {
    return mood.stage === 'playing' ? Math.min(40000, performance.now() - mood.anchor) : mood.elapsed;
  }
  function tick() {
    if (mode() !== 'mood' || mood.stage !== 'playing') return;
    const ms = elapsed();
    if (ms >= 40000) {
      finishMood();
      return;
    }
    const index = Math.floor(ms / 10000);
    if (index !== mood.index) {
      mood.index = index;
      mood.elapsed = ms;
      updateFace(true);
    }
    progress(ms);
  }
  function pause() {
    if (mood.stage !== 'playing') return;
    mood.elapsed = elapsed();
    mood.stage = 'paused';
    clearInterval(ticker);
    if (mode() === 'mood') render();
  }
  function finishMood() {
    clearInterval(ticker);
    mood.stage = 'done';
    mood.elapsed = 40000;
    mood.index = 3;
    render();
    confetti(82);
  }
  function restartMood() {
    clearInterval(ticker);
    mood = { ...state(), text: mood.text, group: mood.group };
  }
  function renderExtra() {
    if (mode() === 'mood') emotion();
    else if (mode() === 'price') prices();
    else if (mode() === 'taboo') taboo();
  }
  function reset() {
    clearInterval(ticker);
    mood = state();
    word = freshWord(0);
    MoodFace.stop();
  }
  async function beforeGo(scene) {
    await saveBids();
    if (mode() === 'mood' && scene !== 'mood') {
      pause();
      MoodFace.stop();
    }
  }
  async function act(a, el) {
    const i = Number(el?.dataset.i);
    switch (a) {
      case 'settle':
      case 'confirmBids':
        await settle(a === 'confirmBids');
        return;
      case 'source':
        await rpc('source', { index: S.lot });
        return;
      case 'skip':
        openPanel(
          'skip',
          'Пропустить товар?',
          '<p>Ответы на этот товар будут удалены. Баллы за него не начислятся.</p>',
          b('close', 'Отмена') + b('skipLot', 'Пропустить', 'arrow', 'primary'),
        );
        return;
      case 'nextLot':
      case 'skipLot':
        await set(a, { index: S.lot });
        closePanel();
        break;
      case 'newTarget':
      case 'wordNext':
        if (a === 'newTarget' && word.bans.some((s) => s.trim())) {
          openPanel(
            'discardBans',
            'Выбрать другое слово?',
            '<p>Введённые запреты будут очищены.</p>',
            b('close', 'Назад') + b('replaceTarget', 'Выбрать', 'shuffle', 'primary'),
          );
          return;
        }
        if (a === 'wordNext') {
          await set('clear');
          raisedNames = [];
        }
        nextWord();
        return;
      case 'replaceTarget':
        closePanel();
        nextWord();
        return;
      case 'custom':
        openPanel(
          'custom',
          'Своё слово',
          `<input id="customWord" maxlength="42" aria-label="Слово или понятие" placeholder="Например, пропущенный звонок"><p>Новое слово очистит пять запретов.</p>`,
          b('applyTarget', 'Выбрать', 'check', 'primary'),
        );
        $('#customWord').focus();
        return;
      case 'applyTarget': {
        const s = $('#customWord').value.trim().replace(/\s+/g, ' ');
        if (!s) throw Error('Введите слово или понятие.');
        word = freshWord(word.idx);
        word.target = s;
        closePanel();
        break;
      }
      case 'explain':
        validateBans();
        return;
      case 'editBans':
        word.playing = false;
        word.broken = -1;
        clearTimer();
        break;
      case 'breach':
        word.broken = word.broken === i ? -1 : i;
        clearTimer();
        break;
      case 'readPrev':
      case 'readNext':
        mood.text = (mood.text + (a === 'readNext' ? 1 : -1) + readings.length) % readings.length;
        break;
      case 'group':
        mood.group = 1 - mood.group;
        $('.scriptTools button').innerHTML = ic('shuffle') + 'Набор ' + (mood.group + 1) + ' из 2';
        updateFace(true);
        return;
      case 'playMood':
        if (mood.stage === 'playing') {
          pause();
          return;
        }
        if (mood.stage === 'done') return;
        mood.stage = 'playing';
        mood.anchor = performance.now() - mood.elapsed;
        clearInterval(ticker);
        ticker = setInterval(tick, 50);
        break;
      case 'jumpMood':
        if (mood.index >= 3) {
          finishMood();
          return;
        }
        mood.elapsed = ++mood.index * 10000;
        mood.anchor = performance.now() - mood.elapsed;
        updateFace(true);
        return;
      case 'newMood':
        await set('clear');
        raisedNames = [];
        mood.text = (mood.text + 1) % readings.length;
        mood.group = 1 - mood.group;
        restartMood();
        break;
      case 'rewindMood':
        restartMood();
        break;
      default:
        return;
    }
    render();
  }
  function keyboard(e) {
    if (mode() !== 'mood' || e.key === 'Escape') return false;
    const a =
      e.code === 'Space'
        ? mood.stage === 'done'
          ? 'newMood'
          : 'playMood'
        : e.key === 'ArrowRight'
          ? mood.stage === 'ready'
            ? 'readNext'
            : mood.stage === 'done'
              ? ''
              : 'jumpMood'
          : e.key === 'ArrowLeft' && mood.stage === 'ready'
            ? 'readPrev'
            : '';
    if (a) {
      e.preventDefault();
      void action(a);
      return true;
    }
    return false;
  }
  document.addEventListener('input', (e) => {
    if (e.target.matches('[data-ban]')) {
      word.bans[Number(e.target.dataset.ban)] = e.target.value;
      $('#wordHint').textContent = 'Enter переводит к следующему слову.';
      $('#wordHint').classList.remove('danger');
    }
    if (e.target.matches('[data-bid]')) {
      const count = $$('[data-bid]').filter((n) => n.value.trim()).length;
      $('#bidCount').textContent = count + ' из ' + active().length;
      $('[data-a="settle"]').disabled = !count;
    }
  });
  document.addEventListener('change', (e) => {
    if (!e.target.matches('[data-bid]')) return;
    try {
      void saveBids();
    } catch (err) {
      report(err);
    }
  });
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' || e.isComposing || e.repeat) return;
    if (e.target.id === 'customWord') {
      e.preventDefault();
      void action('applyTarget');
      return;
    }
    const field = e.target.matches?.('[data-bid]') ? 'bid' : e.target.matches?.('[data-ban]') ? 'ban' : '';
    if (!field) return;
    e.preventDefault();
    const inputs = $$('[data-' + field + ']'),
      next = inputs[inputs.indexOf(e.target) + 1];
    if (next) {
      next.focus();
      next.select();
    } else if (field === 'ban') void action('explain');
    else e.target.blur();
  });
  window.addEventListener('resize', fitReading);
  window.addEventListener('load', () => document.fonts.ready.then(fitReading));
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) pause();
  });
  return {
    word: () => word,
    mood: () => mood,
    render: renderExtra,
    reset,
    beforeGo,
    saveBids,
    growBids,
    action: act,
    keyboard,
    pause,
    flush: () => pending,
  };
})();
