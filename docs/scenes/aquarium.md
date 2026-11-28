# Sahne: AKVARYUM

Görsel kurallar: `docs/STYLE.md`. Paletler: STYLE §7 (su, koi).

## Genom (doğumda rastgele; aralıklar)
| Alan | Aralık |
|---|---|
| tür | koi (kohaku, sanke, showa, ogon), japon (ryukin, oranda, comet), isteğe bağlı beta |
| uzunluk (px, derinlik 0'da) | 208–546 (x1.3) |
| gövde kesit profili | 6 kontrol noktası, her biri taban ±25% |
| omurga segment sayısı | 10–14 |
| kuyruk uzunluğu / yelpaze | 0.25–0.6 gövde / 20–70° |
| yüzgeç boyutları | taban ±30% |
| desen | UV'de eşiklenmiş gürültü, ölçek 2–6, eşikler türe göre (renk sayısı 2–4) |
| temel vuruş frekansı | 0.8–2.2 Hz |
| kişilik | süzülen / atılıp duran / gezgin (ağırlıklı seçim) |
| gürültü ofseti | her varlık için bağımsız (genomdan) |

## Davranış
- Hedef hız ve yön: ofsetli curl/Perlin gürültüsünden; kişilik hız profilini belirler (süzülen: yavaş sabit; atılan: nadir patlama sonra sönüm; gezgin: geniş alan).
- Kaçınma: diğer balıklara (yarıçap ≈ 1 gövde boyu) ve `world.rs` sınır normaline kuvvet.
- Derinlik z∈[0,1]: boyut, parlaklık, çizim sırası (STYLE §2). Balıklar z'de yavaş sürüklenir.
- Omurga: lider-takipçi zinciri; dönüşte gövde C bükülür; kuyruk vuruş frekansı hıza ve gürültüye bağlı (STYLE §10).
- Monitörler arası geçiş: dünya koordinatı sürekli; bitişik kenardan kesintisiz.
- Yüzgeçler bağımsız gürültüyle titrer.

## Yosun
- Monitör başına alttan köklenen verlet zincirleri (8–16 segment), akıntı gürültüsü + yakın balık dalgası ile salınır.
- Yosun büyür; acıkan balık en yakın uca gider, ısırır, segment azalır, yeniden büyür.
- Maliyet ölçülür; kare süresinin %5'ini aşarsa `algae_eating=false` varsayılan (yosun yine salınır).

## Ek
Kabarcıklar (yükselen, hafif sallanan, yoğunluk %0.3–1), kum zemin (`.` `,` `_`), ucuz kostik ışık (düşük frekanslı gürültü, parlaklığı ±8% modüle eder).

## Render
CPU: omurga/yüzgeç noktaları SoA tamponu → GPU. Shader: kesit elipslerinden gövde hacmi, normal, STYLE §3 ışık, desen, yüzgeç ışınları yön karakterleriyle.

## Config
`aquarium.fish_count` (varsayılan 9, kademeyle ölçeklenir), `aquarium.algae`, `aquarium.algae_eating`, `aquarium.bubbles`, `aquarium.caustics`.

## Kabul
- Balıklar iki monitör arasında kesintisiz geçer, bitişik olmayan boşluğa girmez.
- İki balık aynı yüzmez; aynı `--seed` aynı sahneyi verir.
- Bütçe: PERF.md tablosuna işlenmiş, GPU ≤ 2 ms/monitör.
- Görsel kontrol: dönüşte gövde bükülüyor mu, kuyruk geriden izliyor mu.
