<!-- Translation of docs/INSTALL.md, version 8cb987653b42. The English page prevails. -->
# Kurulum, güncelleme ve kaldırma

Her iki sürüm de aynı iki programı içerir ve 64 bit Windows 11 üzerinde yönetici hakları olmadan çalışır.

|  | Kurulum dosyası | Taşınabilir sürüm |
|---|---|---|
| Dosya | `TabSpace-<version>-win-x64-setup.exe` | `TabSpace-<version>-win-x64-portable.zip` |
| Kimler için? | Çoğu kullanıcı için | USB bellekten çalıştırmak, denemek veya kuruluma izin verilmeyen bilgisayarlarda kullanmak isteyenler için |
| Konum | `%LocalAppData%\Programs\TabSpace` veya seçtiğiniz klasör | Arşivi ayıkladığınız klasör |
| Kısayollar ve Windows ile başlatma | Kurulum sırasında sorulur | Windows ile başlatma seçeneği TabSpace içinde **Ayarlar** > **Genel** bölümündedir |
| Ayarlar | Programın yanındaki `state` klasöründe | Aynı yerde |
| Güncelleme | Yeni sürümün kurulum dosyasını çalıştırın | Dosyaları değiştirirken `state` klasörünü koruyun |
| Kaldırma | **Ayarlar > Uygulamalar > Yüklü uygulamalar** | Klasörü silin |

İkisi de imzalanmadığı için Windows bilinmeyen yayımcı uyarısı verebilir. [Ne yapmalısınız?](QUICKSTART.md#2-başlatın) Bunun için Windows korumalarını hiçbir zaman kapatmayın.

## Kurulum

Önce kurulum dilini seçin. TabSpace dilini daha sonraki bir sayfada seçebilirsiniz.

Klasörü belirledikten sonra başlangıç ayarlarını seçin.

- **Standart (önerilen)**. Sekmeler, bölünmüş görünüm, Mission Control ve kısayollar. `Alt+Tab` ve görev çubuğu Windows'ta her zamanki gibi çalışır.
- **Gelişmiş**. Standart özelliklere ek olarak `Alt+Tab` gruplarınızı gösterir ve görev çubuğunda her grup için bir düğme bulunur.

![Başlangıç ayarlarının seçildiği kurulum sayfası](../../images/installer.png)

Sonraki sayfada kısayolları, Windows ile başlatmayı, `Alt+Tab` işlevini, görev çubuğunu ve deneysel [ekran alanlarını](../../SCREEN-SPACES.md) ayrı ayrı ayarlayabilirsiniz. Ekran alanları her iki seçenekte de başlangıçta kapalıdır. Tüm ayarları daha sonra TabSpace içindeki **Ayarlar** bölümünden değiştirebilirsiniz. [Tam ekran uygulamalar için ayrı alan](../../SCREEN-SPACES.md) burada sorulmaz. Bu özellik için uygulamaları TabSpace içinden seçmeniz gerekir.

Kurulum hizmet veya sürücü eklemez, bilgisayarın diğer kullanıcıları için hiçbir şey yüklemez ve yeniden başlatma gerektirmez.

## Güncelleme

Yeni sürümün kurulum dosyasını çalıştırın. Klasör, ayarlar, gruplar, çalışma profilleri, dil ve seçenekler yeniden sorulmadan korunur. Her defasında yalnızca kurulum dili sorulur.

TabSpace çalışıyorsa önce `Ctrl+Alt+Shift+Q` ile çıkarken olduğu gibi tüm pencereleri yerlerine geri getirip kapanır. Kurulum programı bunu doğrular. İşlem başarısız olursa **hiçbir şey değişmez**. TabSpace hiçbir zaman zorla kapatılmaz. Sonraki başlatmada gruplarınız yeniden oluşturulur.

## Kaldırma

**Ayarlar > Uygulamalar > Yüklü uygulamalar > TabSpace > Kaldır** yolunu izleyin. TabSpace tüm pencereleri yerlerine geri getirip kapanır. Bir pencerenin hâlâ ekran dışında olma ihtimali varsa kaldırma işlemi durur ve pencereyi geri getirmek için gereken dosyalar korunur. [Kurtarma](RECOVERY.md) bölümüne bakın.

Silmeyi seçmezseniz ayarlarınız, gruplarınız ve çalışma profilleriniz korunur. Aynı klasöre tekrar kurulum yaptığınızda program bunları bulur. TabSpace'in oluşturmadığı dosyalar hiçbir zaman silinmez.

## Aynı bilgisayarda iki sürüm

Hangi sürümü kullanırsanız kullanın aynı anda yalnızca bir TabSpace kopyası çalışır. İkinci kopyayı başlatmak, ilkinde gruplanabilecek pencerelerin listesini açar.

Kurulum programı taşınabilir kopyayı ayarlarıyla birlikte yerinde bırakır ve üzerine kurulum yapmaz. Ayarları aktarmak için TabSpace'ten çıkın ve taşınabilir kopyanın **`state` klasörünü** yüklü kopyanın klasörüne kopyalayın. Kullanacağınız kopyada **Windows ile başlat** seçeneğini açın. Windows her iki kopya için tek bir başlangıç kaydı tutar.

## Sessiz kurulum

| Kurulum seçeneği | İşlevi |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Pencere açmadan yükler. Çıkış kodu 0 ise işlem tamamlandı, farklıysa hiçbir değişiklik yapılmadı |
| `/DIR="C:\My folder"` | Hedef klasör |
| `/TASKS="startmenu,desktop,startup,alttab,taskbar,screenspaces"` | İlk kurulumda yalnızca belirtilen seçenekleri etkinleştirir |
| `/LANG=en` | Dil |
| `/LOG="file"` | İşlemleri günlüğe kaydeder. Günlük bilgisayarınızdaki dosya yollarını içerir |

TabSpace klasöründeki `unins000.exe` kaldırma programı da ilk ve son seçeneğin yanı sıra `/REMOVESETTINGS=yes` seçeneğini kabul eder.
