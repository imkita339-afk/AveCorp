'use strict';
// A separate audience model. Never mirror host HTML, responses or editable fields.
const live = (() => {
  let stage = false,
    lastFrame = '',
    lastRoom = '',
    currentKey = '',
    phoneRows = [],
    queue = Promise.resolve(),
    hint = -1;
  let latest = 0,
    refreshing = false;
  const text = (sel) => $(sel)?.textContent || '';
  const bids = () => $$('[data-bid]').filter((n) => n.value.trim()).length;
  function room() {
    let key = mode(),
      kind = 'hand',
      open = true,
      prompt = 'Хочу выступить';
    switch (mode()) {
      case 'photo':
        kind = 'photo';
        key += ':' + S.photo;
        open = !!S.photos.length && !revealed;
        prompt = 'Портрет ' + (S.photo + 1) + '. Кто здесь с кем?';
        break;
      case 'price':
        kind = 'price';
        key += ':' + S.lot;
        open = !S.settled;
        prompt = S.products[S.lot].title;
        break;
      case 'taboo':
        kind = 'taboo';
        key += ':' + extra.word().target;
        open = !extra.word().playing;
        prompt = extra.word().target;
        break;
      case 'pitch':
        key += ':' + S.theme;
        open = !S.slide;
        prompt = 'Презентация вслепую';
        break;
      case 'mood':
        prompt = 'Чужие эмоции';
        open = extra.mood().stage === 'ready';
        break;
      case 'pause':
      case 'scores':
        kind = 'idle';
        open = false;
        prompt = mode() === 'pause' ? 'Перерыв' : 'Счёт';
        break;
    }
    return { key, kind, open, prompt };
  }
  function frame() {
    if (overlay === 'phone' && phone) return { scene: 'qr', qr: phone.qr };
    const scene = mode(),
      base = { scene, fx: S.fx, time: text('#time'), mobile: !!phone, players: names() };
    switch (scene) {
      case 'price': {
        const { title, detail, market, image, hint: note } = S.products[S.lot];
        return {
          ...base,
          lot: S.lot,
          count: S.products.length,
          title,
          detail,
          market,
          image,
          hint: hint === S.lot && !S.settled ? note : '',
          total: active().length,
          received: bids(),
          result: S.settled ? { price: S.products[S.lot].price, winners: S.winners } : null,
        };
      }
      case 'photo':
        return {
          ...base,
          number: S.photo + 1,
          total: S.photos.length,
          photo: S.photos[S.photo]?.key,
          answer: revealed ? text('.answer') : '',
          received: phoneRows.length,
        };
      case 'taboo': {
        const w = extra.word();
        return {
          ...base,
          title: w.target,
          words: w.playing ? w.bans : [],
          broken: w.broken,
          received: phoneRows.length,
        };
      }
      case 'pitch':
        return {
          ...base,
          slide: S.slide,
          length: S.deck.length,
          topic: S.topics[S.theme].title,
          prompt: S.topics[S.theme].prompt,
          card: S.deck[S.slide - 1],
          speaker: text('.speaker'),
        };
      case 'mood': {
        const m = extra.mood();
        return {
          ...base,
          caption: text('#moodCaption'),
          face: m.group * 4 + m.index,
          title: text('.script h2'),
          script: text('.reading'),
          status: m.stage,
          seconds: text('#leftSec'),
          progress: $('.track div')?.style.transform,
        };
      }
      case 'scores':
        return {
          ...base,
          leaders: S.game.players
            .map((p) => ({ name: p.name, score: p.score }))
            .sort((a, b) => b.score - a.score),
        };
      default:
        return base;
    }
  }
  function sync() {
    if (!S) return;
    const context = room();
    if (currentKey !== context.key) {
      currentKey = context.key;
      phoneRows = [];
      hint = -1;
      latest = 0;
    }
    if (phone) {
      const sig = JSON.stringify(context);
      if (sig !== lastRoom) {
        lastRoom = sig;
        rpc('room', { context }).catch((e) => {
          lastRoom = '';
          report(e);
        });
      }
    }
    if (stage) {
      const data = frame(),
        signature = JSON.stringify(data);
      if (signature !== lastFrame) {
        lastFrame = signature;
        rpc('present', { data }).catch(report);
      }
    }
    const responses = $('[data-a="inbox"] small');
    if (responses) responses.textContent = String(phoneRows.length);
  }
  function controls() {
    const reply = phone && ['photo', 'taboo'].includes(mode());
    return (
      (reply ? b('inbox', `Ответы <small>${phoneRows.length}</small>`, '', 'inbox') : '') +
      b(
        'phone',
        `<span>${phone ? 'Телефоны' : 'Ведущий'}</span>`,
        'qr',
        phone ? 'lit modeBtn' : 'modeBtn',
        'title="Режим ввода" aria-label="Режим ввода"',
      ) +
      b(
        'project',
        `<span>Проектор</span>`,
        'desk',
        stage ? 'lit stageBtn' : 'stageBtn',
        'title="Экран для зала" aria-label="Экран для зала"',
      )
    );
  }
  function modes() {
    openPanel(
      'phone',
      'Режим ввода',
      phone
        ? `<div class="qr">${phone.qr}<p>Сканируйте камерой телефона в общей сети Wi-Fi. Укажите имя из списка ведущего. Новые задания появятся автоматически.</p><small>${esc(phone.url)}</small></div>`
        : `<div class="modeChoice"><h3>Ведущий вводит ответы</h3><p>Выбран ручной режим. Гости отвечают вслух. Все конкурсы доступны без сети.</p>
       <h3>Гости отвечают с телефонов</h3><p>Добавьте участников и подключите их к одной доверенной сети Wi-Fi с ноутбуком. Включите QR-код. Имя закрепляется за первым ответившим устройством до отключения режима.</p>
       <p>Ручной ввод остаётся доступен. Данные передаются внутри сети по HTTP.</p></div>`,
      phone
        ? b('stopPhone', 'Ручной ввод', '', 'flat') + b('close', 'К игре', 'check', 'primary')
        : b('close', 'Оставить ручной') + b('startPhone', 'Показать QR-код', 'qr', 'primary'),
    );
    sync();
  }
  function projection() {
    openPanel(
      'project',
      'Экран для зала',
      `<p>В Windows нажмите Win + P и выберите «Расширить». AveCorp откроет показ на втором экране. Если экран один, откроется окно предпросмотра.</p>
    <p>Зал видит задание, QR-код и объявленные результаты. Ввод ответов, заявки гостей и настройки остаются у ведущего.</p>`,
      stage
        ? b('stopStage', 'Закрыть показ', '', 'flat') +
            b('stageFull', 'Во весь экран', 'full') +
            b('close', 'К игре', 'check', 'primary')
        : b('startStage', 'Открыть показ', 'desk', 'primary'),
    );
  }
  function inbox() {
    const taboo = mode() === 'taboo';
    openPanel(
      'inbox',
      taboo ? 'Предложения зала' : 'Ответы с телефонов',
      `<p>${taboo ? 'Выберите ассоциации для пяти запретов.' : 'Дайте слово участнику. Балл можно присудить после проверки ответа.'}</p><div id="replies"></div>`,
      b('close', 'К игре', 'check', 'primary'),
    );
    displayReplies();
  }
  function displayReplies() {
    const holder = $('#replies');
    if (overlay !== 'inbox' || !holder) return;
    const taboo = mode() === 'taboo',
      w = extra.word();
    const available = phoneRows.filter((r) => player(r.name)?.active);
    holder.innerHTML =
      available
        .map((r) => {
          const used = taboo && w.bans.some((v) => v.trim().toLowerCase() === r.text.trim().toLowerCase());
          return `<div class="reply"><div><small>${esc(r.name)}</small><strong>${esc(r.text)}</strong></div>
        ${b('useReply', taboo ? (used ? 'Добавлено' : 'В список') : 'Дать слово', taboo ? 'plus' : 'hand', '', `data-i="${r.n}" ${taboo && (used || w.playing) ? 'disabled' : ''}`)}</div>`;
        })
        .join('') || '<p class="waiting">Здесь появятся ответы из текущего раунда.</p>';
  }
  async function collect(close = false) {
    if (!phone) return;
    await queue;
    const expected = room();
    const task = async () => {
      const reply = await rpc('collect', { close });
      if (!reply || reply.key !== expected.key || reply.key !== room().key) return;
      const changed = reply.rows.filter((r) => r.n > latest);
      if (!changed.length && reply.rows.length === phoneRows.length) return;
      phoneRows = reply.rows;
      if (expected.kind === 'price' && !S.settled) {
        const members = active(),
          inputs = $$('[data-bid]');
        for (const r of changed) {
          const n = members.findIndex((p) => p.name === r.name);
          if (inputs[n]) {
            inputs[n].value = r.text;
            inputs[n].dispatchEvent(new Event('input', { bubbles: true }));
          }
        }
        if (changed.length) await extra.saveBids();
      } else if (expected.kind === 'hand') {
        changed.forEach((r) => window.raised(r.name));
      } else if (changed.length) {
        displayReplies();
        if (!panel.open) toast('Получено ответов · ' + phoneRows.length);
      }
      latest = Math.max(latest, ...changed.map((r) => r.n));
      sync();
    };
    queue = task().catch(report);
    await queue;
  }
  async function useReply(n) {
    const row = phoneRows.find((r) => r.n === n);
    if (!row || !player(row.name)?.active) throw Error('Этот ответ уже недоступен.');
    if (mode() === 'photo') {
      if (names().includes(row.name)) {
        closePanel();
        return;
      }
      await draw([row.name]);
      return;
    }
    const input = $$('[data-ban]').find((el) => !el.value.trim());
    if (!input) throw Error('Пять мест заняты. Очистите одно из полей.');
    input.value = row.text;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    displayReplies();
  }

  function lotSelector() {
    const wb = S.products.findIndex((p) => p.market === 'Wildberries');
    const choices = S.products
      .map(
        (p, i) =>
          `<option value="${i}" ${i === S.lot ? 'selected' : ''}>${pad(i + 1)} · ${esc(p.title)}</option>`,
      )
      .join('');
    openPanel(
      'lots',
      'Выбрать товар',
      `<p>${S.settled ? 'Начните новый раунд с любого другого товара.' : 'При смене товара ответы этого раунда будут очищены.'}</p>
      <label class="lotLabel">Товар<select id="lotPick">${choices}</select></label>`,
      (wb >= 0 && wb !== S.lot ? b('openWB', 'К Wildberries', '', 'flat', `data-i="${wb}"`) : '') +
        b('chooseLot', 'Показать', 'play', 'primary'),
    );
  }
  async function act(a, el) {
    switch (a) {
      case 'project':
        projection();
        break;
      case 'startStage':
      case 'stopStage':
        stage = await rpc('projector', { enabled: a === 'startStage' });
        lastFrame = '';
        closePanel();
        drawHeader();
        break;
      case 'stageFull':
        await rpc('stageFull');
        closePanel();
        break;
      case 'inbox':
        await collect();
        inbox();
        break;
      case 'useReply':
        await useReply(Number(el.dataset.i));
        break;
      case 'wildberries': {
        const wb = S.products.findIndex((p) => p.market === 'Wildberries');
        if (!S.settled && bids()) {
          lotSelector();
          $('#lotPick').value = String(wb);
          break;
        }
        if (wb >= 0) {
          await set('chooseLot', { index: wb });
          render();
        }
        break;
      }
      case 'lots':
        lotSelector();
        break;
      case 'chooseLot':
      case 'openWB': {
        const index = a === 'openWB' ? Number(el.dataset.i) : Number($('#lotPick').value);
        if (index !== S.lot) await set('chooseLot', { index });
        closePanel();
        render();
        break;
      }
      case 'hint':
        hint = hint === S.lot ? -1 : S.lot;
        $('#lotHint').hidden = hint !== S.lot;
        el.innerHTML = ic('eye') + (hint === S.lot ? 'Скрыть' : 'Подсказка');
        break;
      default:
        return false;
    }
    sync();
    return true;
  }
  function reconnect() {
    lastRoom = '';
    phoneRows = [];
    latest = 0;
    sync();
  }
  function resume() {
    lastRoom = '';
    sync();
  }
  function init() {
    window.stageClosed = () => {
      stage = false;
      lastFrame = '';
      drawHeader();
      if (overlay === 'project') closePanel();
    };
    setInterval(async () => {
      if (!S || !phone || busy || refreshing) return;
      refreshing = true;
      try {
        await collect();
      } finally {
        refreshing = false;
      }
    }, 480);
    setInterval(() => {
      if (stage || phone) sync();
    }, 150);
  }
  return {
    sync,
    controls,
    modes,
    collect,
    act,
    init,
    reconnect,
    resume,
    reset() {
      hint = -1;
      currentKey = '';
      reconnect();
    },
    hint: () => hint,
    flush: () => queue,
  };
})();
