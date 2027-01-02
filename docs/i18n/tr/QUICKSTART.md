<!-- Translation of docs/QUICKSTART.md, version 34787ed9a89c. The English page prevails. -->
# Hızlı başlangıç

Programı indirip ilk grubunuzu oluşturmanız on dakika sürer. Programlama bilmenize gerek yoktur.

## Gereksinimler

- Intel veya AMD işlemcili bir bilgisayarda **64 bit Windows 11**. Windows 10 ve ARM üzerinde denenmedi.
- Başka bir şey gerekmez. Yönetici haklarına, Visual C++ paketine veya hesaba ihtiyacınız yoktur.

TabSpace **tek bir bilgisayarda denenmiş bir alfa sürümüdür**. İlk denemeden önce çalışmanızı kaydedin ve [bilinen sorunları](KNOWN-ISSUES.md) okuyun.

## 1. İndirin

1. [Sürümler sayfasını](https://github.com/V1rg1lee/TabSpace/releases) açın. Proje dosyaları yalnızca burada yayımlanır. `SHA256SUMS.txt` dosyasını ve aynı programları içeren şu iki dosyadan birini indirin:
   - `TabSpace-<version>-win-x64-setup.exe` çoğu kullanıcı için uygun olan **kurulum dosyasıdır**.
   - `TabSpace-<version>-win-x64-portable.zip` kurulum gerektirmeyen **taşınabilir sürümdür**. [Hangisini seçmeliyim?](INSTALL.md)
2. **Dosyayı doğrulayın.** Dosyanın bulunduğu klasörde boş bir yere sağ tıklayın, **Terminalde Aç** seçeneğini belirleyin ve şu komutu çalıştırın:

   ```powershell
   Get-FileHash .\TabSpace-*
   ```

   Büyük ve küçük harf farkı dışında sonuç `SHA256SUMS.txt` dosyasındaki değerle aynı olmalıdır. Eşleşmiyorsa indirdiğiniz dosyayı silin.
3. Yalnızca taşınabilir sürüm için arşive sağ tıklayın ve **Tümünü Ayıkla…** seçeneğini belirleyin. `Documents\TabSpace` gibi size ait bir klasör seçin. TabSpace ayarlarını programın yanında sakladığından `Program Files` klasörünü kullanmayın.

## 2. Başlatın

- **Kurulum dosyası**. Dosyaya çift tıklayıp adımları izleyin. Emin değilseniz **Standart (önerilen)** seçeneğini koruyun. Her şeyi daha sonra değiştirebilirsiniz.
- **Taşınabilir sürüm**. Ayıkladığınız klasördeki `tabspace.exe` dosyasına çift tıklayın.

Saatin yanında bir simge belirir. Bazen simgeyi görmek için `^` okuna tıklamanız gerekir. Simgeyi her zaman görmek için saatin yanına sürükleyin.

Program imzalanmadığından **Windows bilinmeyen yayımcı uyarısı verebilir**. Dosya doğrulaması başarılıysa **Ek bilgi** ve ardından **Yine de çalıştır** seçeneğini belirleyin. Akıllı Uygulama Denetimi veya kuruluşunuzun ilkeleri nedeniyle size bu seçenek sunulmuyorsa TabSpace o bilgisayarda çalışamaz. Bunun için Windows korumalarını kapatmayın.

## 3. Nasıl çıkacağınızı öğrenin

| Amaç | Yapılacak işlem |
|---|---|
| Tüm pencereleri yerlerine geri getirip çıkmak | **`Ctrl+Alt+Shift+Q`** tuşlarına basın veya simgenin menüsünden **Tümünü geri yükle ve çık** seçeneğini belirleyin |
| Hiçbir şey yanıt vermediğinde aynı işlemi yapmak | Başlat menüsünden **Pencerelerimi geri getir (TabSpace)** seçeneğini kullanın veya `restore-windows.cmd` dosyasını çalıştırın. Bu dosya `tabspace.exe` ile aynı klasördedir |

Her iki durumda da uygulamalarınız açık kalır. Ayrıntılar için [Kurtarma](RECOVERY.md) bölümüne bakın.

## 4. Grup oluşturun

1. İki veya üç pencere açın. Örneğin bir tarayıcı, bir klasör ve bir metin belgesi açabilirsiniz.
2. **`Ctrl+Alt+G`** tuşlarına basın. Ok tuşları ve Space ile pencereleri seçin, ardından Enter tuşuna basın.
3. Üstte her pencere için bir sekme içeren çubuk belirir. Bir sekmeye tıklayın veya `Ctrl+Alt+→` ve `Ctrl+Alt+←` kısayollarını kullanın.

Grubu sekme çubuğundan sürükleyin. Tüm pencereler birlikte hareket eder. Şunları da deneyin:

| Amaç | Yapılacak işlem |
|---|---|
| Pencere eklemek | Pencereyi başlık çubuğundan sürükleyip sekme çubuğuna bırakın |
| Pencereyi gruptan ayırmak | Sekmesini çubuğun dışına sürükleyin |
| İki pencereyi aynı anda görmek | Sekmeyi kendi penceresinin üzerine, kenara yakın bir yere sürükleyin. Alan maviye dönünce bırakın. [Bölünmüş görünüm](../../LAYOUTS.md) açılır |
| Daha fazla seçenek görmek | Bir sekmeye sağ tıklayın |

![Grubun sekme çubuğuna bırakılan terminal ve nereye ekleneceğini gösteren bilgi kartı](../../images/real-tabs.png)

## 5. Tümünü görün

Mission Control için **`Ctrl+Alt+M`** tuşlarına basın. Üstte alanlarınızı, altta gruplarınızı ve pencerelerinizi görürsünüz. Bir öğeye gitmek için tıklayın. Başka alana taşımak için sürükleyin. Aramak için yazın, kapatmak için `Escape` tuşuna basın.

| Tuşlar |  |
|---|---|
| `Ctrl+Alt+P` | Komut paleti. Ne yapmak istediğinizi yazın |
| `Ctrl+Alt+S` | Geçiş menüsü. Gruplar ve pencereler son kullanılandan başlayarak listelenir |

Simgenin menüsündeki **Ayarlar** > **Klavye kısayolları** seçeneğiyle tüm kısayolları değiştirebilirsiniz. Dili değiştirmek için aynı menüden **Ayarlar** > **Genel** > **Dil** seçeneğini kullanın.

## Başlangıçta kapalı özellikler

Simge > **Ayarlar** bölümünden şu özellikleri açabilirsiniz: `Alt+Tab` ile gruplar arasında geçiş, görev çubuğunda her grup için bir düğme, köşeler, kenarlar ve hareketler, otomatik kurallar, her ekran için ayrı alanlar, tam ekran uygulamalar için ayrı bir alan ve Windows ile başlatma. [Özelliklerin işlevleri ve sınırları](KNOWN-ISSUES.md#başlangıçta-kapalı-özellikler)

## Kaldırma

- **Yüklü sürüm**. Windows'ta **Ayarlar > Uygulamalar > Yüklü uygulamalar > TabSpace > Kaldır** yolunu izleyin. Ayarlarınızın da silinip silinmeyeceği sorulur.
- **Taşınabilir sürüm**. **Ayarlar** > **Genel** > **Windows ile başlat** seçeneğini açtıysanız kapatın. `Ctrl+Alt+Shift+Q` ile çıkıp klasörü silin. Ayarlarınız ve çalışma profilleriniz `state` alt klasöründedir. Tekrar kullanmayı düşünüyorsanız bir kopyasını saklayın.

[Ayrıntılar](INSTALL.md#kaldırma)

## Bir sorun çıkarsa

Pencereler görünmüyorsa [Kurtarma](RECOVERY.md) bölümünü okuyun, ardından [sorunu bildirin](https://github.com/V1rg1lee/TabSpace/issues/new/choose). En son ne yaptığınızı, sürümü (dosya adında yazar) ve ne gördüğünüzü belirtin. Kişisel ekran görüntüleri veya belge başlıkları eklemeyin.

Sırada [Kullanım kılavuzu](USER_GUIDE.md) var.
