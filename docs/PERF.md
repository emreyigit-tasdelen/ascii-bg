# PERF

## Bütçe
| Kaynak | Hedef |
|---|---|
| GPU kare süresi | ≤ 2 ms / monitör |
| CPU sim | ≤ 1 ms / kare |
| RAM | ≤ 100 MB |
| Boştayken CPU (duraklatılmış) | ~%0 |
| Varsayılan fps üst sınırı | 30 |

## Yöntem
`ascii-bg --bench N` (N kare): ortalama ve p99 kare süresi (GPU zaman damgası + CPU), CPU sim süresi, çalışma kümesi RAM. Çıktı tek satır CSV benzeri metin. Her ölçüm: sahne, kademe, monitör sayısı/çözünürlük, GPU, güç durumu (pil/priz), tarih.
Hibrit GPU'lu makinede her iki GPU'da, pilde ve prizde ayrı ölçülür. Bütçeyi aşan özellik varsayılan kapalı olur.

## Ölçümler (doldurulacak)
| Tarih | Görev | Sahne | Kademe | Monitör | GPU | Güç | GPU ort/p99 ms | CPU sim ms | RAM MB |
|---|---|---|---|---|---|---|---|---|---|
| | | | | | | | | | |
