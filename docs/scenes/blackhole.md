# Sahne: KARADELİK

Tamamen shader. Görsel kurallar: `docs/STYLE.md`. Paletler: STYLE §7 (sıcak, mavi-beyaz, mor).

## Genom (her açılışta rastgele)
| Alan | Aralık |
|---|---|
| gölge yarıçapı R_s (monitör kısa kenarının oranı) | 0.10–0.20 |
| dönüş yönü | ±1 |
| eğim (yandan görünüş) | 70°–85° |
| disk iç / dış yarıçap | 1.5–2.2 R_s / 4–7 R_s |
| türbülans tohumu | 32 bit |
| palet | sıcak / mavi-beyaz / mor |
| jet | var/yok (%35), uzunluk 3–8 R_s |

## Fizik ve çizim
- Hücre → disk düzlemi (yarıçap r, açı φ) dönüşümü; gaz dairesel yörüngede, açısal hız ω ∝ r^−1.5 (içte hızlı), türbülans ofsetli gürültü.
- Lensleme (yaklaşık): ışın sapması ∝ R_s / mesafe; arka plan yıldızları bükülür. Diskin arka yarısı gölgenin üstünde halka olarak görünür; çizgiler diskten kesintisiz devam eder.
- Foton halkası: gölge kenarında ince halka, yön karakterleriyle (STYLE §5).
- Doppler: yaklaşan taraf parlaklığı ×(1+0.6·β cosφ'), uzaklaşan azalır.
- Sıcaklık → hem karakter yoğunluğu hem renk (palet basamağı).
- Yörüngede dolaşan kıvılcımlar (16–48 nokta, shader'da hash ile).
- Olaylar (Poisson): yıldız/madde akıntısı (ort. 90 sn), nadir "parlama + şok halkası" (ort. 6 dk).

## Çoklu ekran
Yalnız tek monitörde. `blackhole.placement = primary | center`; `blackhole.others = stars | off` (varsayılan stars: sönük ucuz yıldız alanı; F4'te yıldız sahnesiyle ortak kod).

## Config
`blackhole.placement`, `blackhole.others`, `blackhole.palette = random|fire|blue|purple`, `blackhole.jet = random|on|off`.

## Kabul
- Derleniyor, `--bench` karadelik monitörü GPU ≤ 2 ms (Orta kademe dahil kademe düşüşü çalışır).
- Her açılışta farklı görünüm; `--seed` ile tekrarlanır.
- Görsel kontrol: disk arka yarısı gölge üstünde halka, Doppler asimetrisi, diğer monitörde yıldızlar.
