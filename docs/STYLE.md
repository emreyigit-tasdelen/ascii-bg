# STYLE — görsel ve hareket dili

Tüm sahne spec'leri bu dosyaya referans verir. Yalnız estetik ilham; kod/görsel kopyalanmaz.

## 1. Hücre
- Taban hücre 6×10 px, font ~11 px; DPI ölçeğiyle çarpılır; `cell_w`, `cell_h` config'den.
- 1440p'de ~430×144 hücre/monitör. Hücre en-boy oranı 10/6 ≈ 1.67 (yükseklik/genişlik).
- Yön karakteri hesabı fiziksel piksel vektörüyle yapılır (hücre indeks farkıyla değil), böylece oran otomatik hesaba katılır.

## 2. 3B ve derinlik
- Nesneler 3B nokta/yüzey; ortografik/hafif perspektif izdüşüm, z-tamponu (uzak önce, yakın üstte).
- Derinlik d∈[0,1] (0 yakın): boyut ×(1−0.5d), parlaklık ×(1−0.6d), doygunluk ×(1−0.5d), sis rengine karışım d.

## 3. Işık
- Sabit ışık yönü L = normalize(−0.4, −0.7, 0.6) (sol-üst-ön).
- Parlaklık = ambient 0.15 + 0.85·max(0,N·L) + rim 0.4·(1−N·V)^3; yüzey dokusu (pul) ±0.1 çarpan.

## 4. Parlaklık → karakter
- Rampa (seyrek→yoğun): ` .,:;il1+=*xzo0O8B$#@` (21 sınıf). Parlaklık 0..1 → sınıf indeksi.
- Sınıf başına en fazla 3 glyph "eş yoğunluk" grubu (ör. `.`/`,`/`'`); dolu bölgede glyph = grup[hash(hücre, zaman bölmesi, 8 Hz)], kenar hücrelerinde zaman terimi sabit.

## 5. Yön karakterleri
- Kenar yönü θ (fiziksel piksel uzayı), 4 sektör: `-` (0°), `/` (45°), `|` (90°), `\` (135°); `_` yalnız zemin çizgilerinde.
- Çizgi benzeri yapılar (yüzgeç ışını, yosun, fener ipi, foton halkası) bunlarla çizilir.

## 6. İnce yapılar
- Uç yoğunluğu mesafeyle üstel düşer: yoğunluk×exp(−k·s), k≈3; rampanın alt sınıflarında biter, sert kenar yok.

## 7. Renk
- Sahne başına en fazla 5 basamaklı palet; parlaklık palet basamağını seçer (yumuşak enterpolasyon).
- Zemin ≈ #05060A. Toz/kabarcık/yıldız noktaları: yoğunluk %0.3–1, soluk.
- Paletler:
  - Sıcak (karadelik/fener): #2A0505 → #8B1A0A → #E8541A → #F5A623 → #FFE9A8
  - Mavi-beyaz: #04122B → #0B3A7A → #2E86DE → #9CD3FF → #F2FAFF
  - Mor: #12041F → #3F0F6B → #8E2DE2 → #D58BFF → #FFEAFF
  - Akvaryum su: #031318 → #06303A → #0B5A66 → #2EA3A0 → #A8E6D8
  - Koi: kırmızı #D8381C, beyaz #F3EBDD, siyah #15151A, altın #E8B64A (desen eşikleri sahne spec'inde)
  - Yıldız: sıcaklık 3000–12000 K → #FFB070 … #FFF4E8 … #A9C8FF
  - Fener: #FF7A1A → #FFB347 → #FFE08A

## 8. Son işlem
- Frame blend: çıkış = max(yeni, önceki × 0.82). Bloom: parlak glyph çevresine 2 hücre yarıçaplı yumuşak ışık. İkisi config'den kapanır (`blend`, `bloom`).

## 9. HUD (varsayılan kapalı)
- Sol alt köşe, soluk (%35 opaklık): `fish 9 · letters 41,203 · fps 30`. Tray'den açılır.

## 9.1 İmza
- Metin: `github.com/emreyigit-tasdelen`. Sağ alt köşe, en sağdaki (dünya sağ-alt) monitörün sağ alt köşesine hizalı, 2 hücre iç boşluk; %35 opaklık, HUD ile aynı font/renk. Yalnız o monitörde; varsayılan açık, `signature = false` ile kapanır. Tam ekran uygulama varken o monitör zaten durur.

## 10. Hareket dili (balık; diğerleri uyarlar)
- Gövde: yan profil + kesit elipsleriyle süpürülmüş 3B hacim; dönünce önden/yandan doğru görünür.
- Yüzme dalgası baştan kuyruğa; genlik ∝ s² (s: 0 baş, 1 kuyruk uç); baş hafif ters salınır; dönüşte omurga C şekli; kuyruk gövdeyi bir vuruş geriden izler, uçta titrer; vuruş frekansı hıza göre artar.
- Yan yüzgeç kürek çeker, sırt yüzgeci dalgalanır; yüzgeç kökte dolu, uçta ışınlara ayrılıp seyrelir.
- Göz ve ağız (açılıp kapanma) küçük ama var; ara sıra bir pul yıldız gibi parlar.
- Kişilik genomdan: süzülen / ani atılıp duran / uzakta dolaşan.
