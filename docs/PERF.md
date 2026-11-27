# PERF

## Bütçe
| Kaynak | Hedef |
|---|---|
| GPU kare süresi | ≤ 2 ms / monitör |
| CPU sim | ≤ 1 ms / kare |
| RAM | ≤ 150 MB taban + ≤ ~40 MB / ek 1080p pencere (D22) |
| Boştayken CPU (duraklatılmış) | ~%0 |
| Varsayılan fps üst sınırı | 30 |

## Yöntem
`ascii-bg --bench N` (N kare): ortalama ve p99 kare süresi (GPU zaman damgası + CPU), CPU sim süresi, çalışma kümesi RAM. Çıktı tek satır CSV benzeri metin. Her ölçüm: sahne, kademe, monitör sayısı/çözünürlük, GPU, güç durumu (pil/priz), tarih.
Hibrit GPU'lu makinede her iki GPU'da, pilde ve prizde ayrı ölçülür. Bütçeyi aşan özellik varsayılan kapalı olur.

## Ölçümler (doldurulacak)
| Tarih | Görev | Sahne | Kademe | Monitör | GPU | Güç | GPU ort/p99 ms | CPU sim ms | RAM MB |
|---|---|---|---|---|---|---|---|---|---|
| 2026-11-27 | T1.12 | test (NullScene) | 0, blend açık | 2 sahte 1920x1080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 16.2 / p99 26.8 (kare süresi, vsync bekleme dahil; GPU zaman damgası yok) | ~0 | 159 (D22 bütçesi içinde) |

Not: bench fps sınırını kaldırır (≈60 fps, Fifo); CPU %20,5 (1 çekirdek) bu yüzden 30 fps varsayılanından yüksektir. RAM aşımı (159 MB) F1 sonrası araştırılacak (pencere başına dokular + DX12 tabanı). Bloom maliyeti henüz ölçülmedi (config `bloom=true` ile `--bench`).
| 2026-11-28 | T3.3 | akvaryum, 10 balik | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 18.4 / p99 34.9 (vsync dahil) | CPU %27,8 (bench, fps sınırsız) | 198 (D22 bütçesi içinde) |
| 2026-11-28 | T3.6 | akvaryum + yosun (16 zincir) | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 19–26 / p99 ~36 (3 ölçüm, gürültülü; T3.3'e göre belirgin fark yok) | CPU %21–33 (bench) | 197–200 (D22 bütçesi içinde) |
| 2026-11-28 | T3.7 | yosun yeme (algae_eating=true) | — | — | — | — | CPU sim maliyeti ~24 balık × 16 zincir ≈ 400 işlem/adım @30 Hz (<%0,1 tahmini, %5 kapısının çok altında; varsayılan AÇIK) | — | — |
| 2026-11-28 | T3.8 | akvaryum tam (kabarcik, kum, kostik isik) | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 18.5 / p99 29.4 | CPU %63 (bench, bir ölçüm) | 200 (D22 bütçesi içinde) |
| 2026-11-28 | T4.1 | yildizlar (3 katman) | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 17.9 / p99 32.5 (sabit maliyet baskın: ASCII+post+vsync; sahne payı ayrıştırılamadı) | CPU %45 (bench) | 199 |
| 2026-11-28 | T5.2 | fenerler (≤24) | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 20.78 / p99 35.57 | CPU %17.6 (bench) | 196 |
| 2026-11-28 | T5.3 | fenerler + manzara + yansima (--scenery) | 0, blend açık | 2.560x1.440 + 1.920x1.080 | Iris Xe / DX12 | priz? (doğrulanmadı) | ort 20.0 / p99 34.9 (manzarasız 20.8: fark ölçüm gürültüsü içinde) | CPU %36.6 (bench) | 199 | varsayılan KAPALI (lanterns.scenery/reflection) |

## T6.3 özeti
Tüm sahneler tek GPU'da (Iris Xe / DX12) ölçüldü; ikinci GPU ve pil/priz karşılaştırması DOĞRULANMADI (donanım yok / kullanıcı ölçümü gerekir). Sahneler arası fark ölçüm gürültüsü içinde; kare süresi büyük ölçüde sabit maliyet + vsync.
