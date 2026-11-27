# Sahne: UÇAN ÇİN FENERLERİ

Görsel kurallar: `docs/STYLE.md`. Palet: STYLE §7 (fener).

## Genom
| Alan | Aralık |
|---|---|
| boyut (px, derinlik 0) | 60–180 |
| şekil oranı (yükseklik/genişlik) | 1.1–1.5 |
| kaldırma kuvveti | 20–45 px/sn² |
| salınım genliği/frekansı | 2–8° / 0.2–0.6 Hz |
| alev titreme (frekans, derinlik) | 3–9 Hz / 0.1–0.35 |
| ömür | 90–240 sn (üstte/uzakta söner) |
| derinlik z | 0–1 |

## Davranış
- Doğum: ekran altından rastgele (Poisson); bazen "festival dalgası" kümeleri (ort. 12 dk'da bir, 15–40 fener, birkaç saniyeye yayılır).
- Kuvvetler: kaldırma + yüksekliğe göre değişen rüzgar (gürültü alanı, yükseldikçe kuvvetlenir) + hafif dönme.
- Parıltı yoğunluğu alev titremesiyle, üstte ve uzakta azalır; derinlik STYLE §2.
- Rüzgarla bitişik monitörler arası geçer; dünya dışına çıkana çekim yok, ömür/sönme ile kaybolur.
- Fener ipi: yön karakterleriyle çizilen ince çizgi, uçta seyrelir.

## İsteğe bağlı
Prosedürel tepe/ağaç silueti (alt şerit) ve su yansıması (dikey çevrilmiş, sönük). `lanterns.scenery`, varsayılan kapalı; maliyet ölçülür.

## Config
`lanterns.count` (kademeyle ölçeklenir), `lanterns.festival`, `lanterns.scenery`, `lanterns.reflection`.

## Kabul
- Fener monitörler arası geçer; sayı kademe düşüşünde azalır.
- Aynı `--seed` aynı akışı verir.
- Görsel kontrol: alev titremesi, rüzgar yönü yükseklikle değişiyor, üstte sönme.
