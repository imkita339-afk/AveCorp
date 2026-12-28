# Чужие эмоции

Встроенный ImageGen создал восемь портретов одного вымышленного офисного сотрудника. Для второго раунда образцом послужил исходный рисунок первого. Каждая сетка WebP размером 1248 × 1248 пикселей содержит четыре портрета по 624 × 624 пикселя.

| Кадр | Первый раунд, moods1.webp | Второй раунд, moods2.webp |
| --- | --- | --- |
| 1. Сверху слева | Выиграл миллион | Влюбился с первого взгляда |
| 2. Сверху справа | Обиделся как ребёнок | В офисной микроволновке опять разогрели рыбу |
| 3. Снизу слева | Подозреваемый на допросе | Оказался прав в споре со всем отделом |
| 4. Снизу справа | Тренер после разгромного поражения | Вспомнил, что оставил микрофон включённым |

## Запросы для ImageGen

### ui/art/moods1.webp

```text
Use case: stylized-concept. A SQUARE image. A perfectly precise 2×2 sprite sheet of FOUR EQUAL SQUARE portrait photographs, edge to edge, no border, no gaps, no gridlines, straight central vertical and horizontal cuts at x=50%, y=50%. Each cell must work as its own square character portrait. Four images of the SAME original imaginary adult character expressing four completely different hilarious emotions, in exactly the SAME camera position and scale and same frontal head pose across all four frames.

A premium handmade 3D stop-motion clay puppet, a charismatic mustachioed 42-year-old office worker. Distinctive funny, loveable adult face with broad peach cheeks, a large rosy round nose, dark chocolate auburn short hair with a single neat curved quiff and tiny streaks of grey at both temples, two expressive sculpted dark eyebrows, round white eyeballs with dark brown irises and shiny catchlights, thick chestnut moustache split neatly in the middle, round ears, subtle freckles. Same turquoise button-down shirt collar and a small violet necktie visible at bottom in ALL frames. Excellent professional character craftsmanship, beautifully tactile colored plasticine with faint tiny thumbprints and tool marks, matte surfaces, gorgeous diffused studio key light from upper left, warm soft shadows and rim light. No known characters, no celebrities, no lettering. An original design. Warm, funny theatrical acting.

Exact same eye-level frontal head-and-shoulders composition in each cell. Center each face precisely with nose at the cell's center. Entire head including hair and ears inside each square with comfortable breathing space above and on both sides. 10% space above hair, shoulders cut at bottom. Every emotion must be immediately legible through exaggerated facial acting, not props. Keep both eyes clear. No hands, no speech bubbles. Four clean solid pastel studio backgrounds.

TOP LEFT, mint green backdrop: HE JUST WON A MILLION. Overwhelming explosive ecstatic joy, both eyebrows high, sparkling huge delighted wide eyes, rosy cheeks stretched by an enormous open-mouthed smile showing a band of upper teeth and laughing tongue. A few tiny pieces of gold confetti around his head.
TOP RIGHT, powder pink backdrop: THE VERY SAME ADULT IS SULKING LIKE A LITTLE KID, deeply offended. Lower lip ridiculously pushed out and trembling, puffed-up cheeks, eyebrows frowning, eyes stubbornly looking off to the side and up, one tiny tear welling on lower eyelid. A comically extreme pout.
BOTTOM LEFT, pale periwinkle blue backdrop: A GUILTY SUSPECT UNDER INTERROGATION. His head is straight to camera but both pupils dart nervously far sideways, suspicious narrowed eyes, one eyebrow lifted and one low, teeth tightly clenched in an anxious crooked grimace, two large glossy cartoon clay sweat drops rolling down one temple. A slightly harsher overhead interrogation light.
BOTTOM RIGHT, pale apricot orange backdrop: A DEMORALIZED SPORTS COACH AFTER A HUMILIATING DEFEAT. Crushed expression of total despair, drooping brows rising at the inside ends, half closed tired eyes cast down, mouth hanging sadly open in a heavy downturned sigh, limp moustache. A bright scarlet sports sweatband low across his forehead below the hairline, silver coach's whistle on a cord if in frame.

No captions or numerals or text, no logos, no watermark, no separators. Four equal squares only.
```

### ui/art/moods2.webp

```text
Use case: identity-preserve. Image 1 is the exact reference for our own original clay office worker, the 2×2 square sprite sheet composition, render style, camera and likeness. Create a second SQUARE sheet showing four NEW and very distinct comic expressions, keeping exactly the same man, same face, same nose, moustache, hairline, brown quiff, grey sideburns, freckles, same turquoise button-down shirt collar and violet tie. Keep the same delightful tactile handcrafted 3D stop-motion clay textures and beautiful warm studio light. All four faces must match the reference character and look directly forward at camera. No sports headband, whistle, sweat drops, gold confetti, tears or other accessories from the previous expressions.

Square 2×2 sprite sheet of FOUR EQUAL SQUARE photographic portraits, with edges touching, no border, no gaps, no gridlines, straight central vertical and horizontal cuts at x=50%, y=50%. Keep identical centered camera position, head size and scale across the four portraits, framing each full head with a bit more headroom above the hair and horizontal space both sides. Show entire hair, both ears and the turquoise collar below the chin in every square. Individual clean solid pastel studio backdrops.

TOP LEFT, soft lilac background: SMITTEN AND MADLY IN LOVE AT FIRST SIGHT. His big shining white eyes have huge glossy bright ruby-red heart-shaped pupils made of clay in place of normal pupils. Exaggerated blushing pink apple cheeks, dreamily raised eyebrows, lips pursed forward for a comic kiss under a curled moustache. Two tiny red sculpted hearts floating beside his head.
TOP RIGHT, pale chartreuse yellow green background: HE SMELLS SOMETHING TRULY REVOLTING. Exaggerated disgust, scrunching up his nose with little wrinkles on the nose bridge, squinting eyes squeezed almost shut, upper lip curled up at one side revealing teeth, pink tongue poking out dangling to one side as if about to be sick. A faint sickly green tinge across his cheeks. Hilarious overacting.
BOTTOM LEFT, pastel turquoise sky blue backdrop: SMUGLY VINDICATED, HE WAS RIGHT ALL ALONG. Extreme self-satisfied cocky asymmetric smirk stretched to one side, one eyebrow lifted very high, the other low, half-lidded sly eyes gazing straight at us, chin slightly raised, curling one tip of his brown moustache upwards. No tears or sweat. A portrait of smug superiority.
BOTTOM RIGHT, soft butter yellow backdrop: SUDDEN SHOCK AND ABSOLUTE TERROR ON REALIZING HIS MICROPHONE WAS ON. Both white eyes bulging wide, tiny pinpoint dark pupils, eyebrows dramatically raised to his hairline, jaw dropped, vertical oval open mouth in the shape of an O gasping in frozen horror. Cheeks pale from shock. Black call center headset with cushioned earphones and a small boom mic ending next to his mouth, glowing tiny red recording indicator on the microphone.

Facial acting and emotion above all. No hands, no speech bubbles, no captions or numerals or text, no logos, no watermark, no separators. Four equal squares only.
```
