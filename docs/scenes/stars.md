# Sahne: YILDIZLAR

Görsel kurallar: `docs/STYLE.md`. Palet: STYLE §7 (yıldız).

## Genom / sahne parametreleri (açılışta rastgele)
| Alan | Aralık |
|---|---|
| katman sayısı | 3–5 (paralaks, hız oranı 1:2:4...) |
| kayma yönü | rastgele açı, 0.2–1.5 px/sn (en yakın katman) |
| yıldız yoğunluğu | katman başına %0.3–1.2 hücre |
| samanyolu bandı | açı rastgele, genişlik 0.12–0.25 ekran, yoğunluk ×3–6 |
| bulutsu | düşük frekanslı gürültü, parlaklık ≤ 0.2, bir renk tonu |

## Yıldız başına (shader hash ile, saklanmaz)
- Parıldama faz ve frekans (0.2–1.5 Hz), renk sıcaklığı 3000–12000 K (STYLE paleti), parlaklık sınıfı (büyük/orta/küçük → rampa üst/orta/alt).

## Olaylar (Poisson, CPU küçük ajan listesi, dünya koordinatı)
- Kayan yıldız: ort. 25 sn, hız 800–2000 px/sn, uzunluk 80–300 px, kuyruk yön karakterleri + seyrelme.
- Kuyruklu yıldız: ort. 15 dk, yavaş, uzun kuyruk, monitörler arası geçer.

## Çoklu ekran
Katman kaymaları dünya koordinatında hesaplanır: monitörler arası sürekli. Karadelik sahnesinin `others=stars` kipi bu kodu paylaşır.

## Config
`stars.layers`, `stars.density`, `stars.milkyway`, `stars.nebula`, `stars.shooting`, `stars.comets`.

## Kabul
- Bench: GPU ≪ 2 ms (en ucuz sahne), CPU ~0.
- Kayan yıldız monitör sınırından kesintisiz geçer.
- Görsel kontrol: paralaks, parıldama, band ve bulutsu aşırı parlak değil.
