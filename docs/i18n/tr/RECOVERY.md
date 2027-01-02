<!-- Translation of docs/RECOVERY.md, version 56d4efacdf8b. The English page prevails. -->
# Kurtarma

TabSpace bir sekmeyi göstermek için grubun diğer pencerelerini ekranların hemen dışına taşır. Bunlar uygulamaların normal pencereleridir. TabSpace dursa bile uygulamalar çalışmaya devam eder. Ancak ekran dışında kalan pencere geri getirilene kadar görünmez. TabSpace çıkışta pencereleri geri getirir. Program çökerse bunu gözcü işlem adı verilen ikinci bir işlem yapar. Bu önlemler yeterli olmazsa aşağıdaki adımları izleyin.

## Sırayla deneyin

|  | Yapılacak işlem | Sonuç |
|---|---|---|
| 1 | **`Ctrl+Alt+Shift+Q`** tuşlarına basın | Tüm pencereler yerlerine döner ve TabSpace kapanır |
| 2 | Saatin yanındaki simgenin menüsünden **Tümünü geri yükle ve çık** seçeneğini kullanın | Aynı işlem yapılır |
| 3 | Programı yüklediyseniz Başlat menüsünden **Pencerelerimi geri getir (TabSpace)** seçeneğini kullanın. Ayrıca program klasöründeki **`restore-windows.cmd`** dosyasına çift tıklayabilir veya `.\tabspace.exe restore` komutunu çalıştırabilirsiniz | Aynı işlem dışarıdan başlatılır. TabSpace artık çalışmıyorsa veya üç saniye içinde yanıt vermezse pencereler kurtarma günlüğündeki konumlarına taşınır |
| 4 | `tabspace.exe` işlemini Görev Yöneticisi'nden (`Ctrl+Shift+Esc`) sonlandırın | Gözcü işlem birkaç saniye içinde pencereleri geri getirir |
| 5 | `tabspace.exe` dosyasını yeniden çalıştırın ve programdan çıkın | Program başlatılırken beklenmedik kapanma nedeniyle ekran dışında kalan pencereleri geri getirir |

Yalnızca bir ekranın diğer alanlarındaki pencereler görünmüyorsa simgenin menüsünden **Tüm alanlardaki pencereleri göster** seçeneğini kullanın. TabSpace çalışmaya devam eder.

## Bir pencere hâlâ görünmüyorsa

TabSpace olmadan, yalnızca Windows ile şunları deneyin:

1. `Alt+Tab` ile pencereye geçin veya görev çubuğundaki düğmesine tıklayın.
2. `Win+Shift+←` veya `Win+Shift+→` ile etkin pencereyi başka bir ekrana taşıyın. `Win+↑` pencereyi büyütür.
3. `Win+Tab` ile pencerenin başka bir masaüstünde olup olmadığını kontrol edin.

Kendi kendine kapanan bir uygulama görev çubuğunda artık görünmez. TabSpace yalnızca siz istediğinizde pencere kapatır.

## Bilgisayarı yeniden başlattıktan sonra

Önceki pencereler her zamanki gibi kapanır. Aynı uygulamalar açıldığında gruplarınız yeniden oluşturulur. Bunu önlemek için `regroup = no` satırını `state\settings.txt` dosyasına ekleyin.

## Kurulum veya kaldırma işlemi durduysa

TabSpace kapanıp tüm pencereler geri gelene kadar hiçbir şey değiştirilmez. İleti hangi koşulun sağlanmadığını belirtir.

1. **TabSpace hâlâ çalışıyor**. Yukarıdaki 1, 2 ve 4. adımları uygulayıp yeniden deneyin.
2. **Bazı pencereler yerlerine dönmemiş olabilir**. 3. veya 5. adımı uygulayıp yeniden deneyin. Aynı ileti tekrar çıkarsa yukarıda açıklandığı gibi pencerelerinizi kontrol edin. Hepsi yerindeyse `state\journal.txt` dosyasını yeniden adlandırıp tekrar deneyin.

Bir pencere ekran dışındayken TabSpace klasörünü silmeyin. Pencereyi geri getirmek için gereken dosyalar bu klasördedir.

## Ayarlar programın başlamasını engelliyorsa

1. TabSpace'ten çıkın.
2. `state` klasörünü yeniden adlandırın. Bu klasör `tabspace.exe` dosyasının yanındadır. Sonraki başlatmada varsayılan ayarlarla yeni bir klasör oluşturulur.
3. Gruplarınız, kurallarınız ve çalışma profilleriniz (`state\profiles`) eski klasörde kalır. Gerekenleri geri kopyalayın.

Ayarlardaki veya bir dil dosyasındaki bozuk satır atlanır ve programın başlamasını engellemez.

## Denetimi Windows'a geri verme

| Seçenek (başlangıçta kapalı) | Kapatmak için |
|---|---|
| Alt+Tab ile geçiş menüsü, görev çubuğunda gruplar | Simge > **Ayarlar** > **Geçiş menüsü ve Windows** > **Denetimi Windows'a geri ver** |
| Her ekranın kendi alanları olsun | Simge > **Ayarlar** > **Alanlar** |
| Köşeler, kenarlar ve hareketler | Simge > **Ayarlar** > **Köşeler, kenarlar ve hareketler** |
| Windows ile başlat | Simge > **Ayarlar** > **Genel** > **Windows ile başlat** |

## Sorunu bildirin

[Bir sorun kaydı açın](https://github.com/V1rg1lee/TabSpace/issues/new/choose) ve kullandığınız sürümle birlikte en son ne yaptığınızı belirtin. `state\diagnostic.log` dosyası yardımcı olur. Program adlarını, konumları ve saatleri içerir, pencere başlıklarını içermez. **Göndermeden önce okuyun** ve `state` klasöründeki diğer dosyaları göndermeyin.

## Neler denendi?

Tek bir bilgisayarda test pencereleriyle şu durumlar denendi: sürükleme, masaüstü değiştirme, tam ekran kullanımı ve çalışma profilini geri yükleme sırasında zorla sonlandırma, iki işlemi art arda sonlandırma, ekran bağlantısının kesilmesi (benzetim) ve bozuk günlükler. TabSpace **ve** gözcü işlem tam olarak aynı anda sonlandırılırsa 3. veya 5. adımı uygulayana kadar pencereler geri gelmez.
