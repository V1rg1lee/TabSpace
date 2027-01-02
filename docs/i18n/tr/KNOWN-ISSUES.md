<!-- Translation of docs/KNOWN-ISSUES.md, version fe40c7fc5755. The English page prevails. -->
# 0.6.1-alpha.5 sürümündeki bilinen sorunlar

Bu alfa sürümünü az sayıda kişi kullanıyor. **Tek bir bilgisayarda** denendi (Windows 11 derleme 26300, 120 ve 96 dpi değerlerine ayarlanmış iki ekran). [Nasıl çıkacağınızı](RECOVERY.md) unutmayın ve çalışmanızı her zamanki gibi kaydedin.

## Karşılaşabileceğiniz sorunlar

|  |  |
|---|---|
| İmzasız program | Kurulum programının ve TabSpace'in sertifikası yoktur. İlk çalıştırmada SmartScreen uyarı verebilir, Akıllı Uygulama Denetimi çalıştırmayı engelleyebilir |
| Kurulum programı | GitHub makinelerinde (Windows Server 2025, tek ekran) otomatik testlerle ve Windows 11 üzerinde bir kişi tarafından elle denendi |
| Windows 10, ARM ve diğer Windows 11 derlemeleri | Denenmedi |
| Birden çok ekran | Yalnızca 120 ve 96 dpi. 0.6.1-alpha.4 ve alpha.5 ile gelenler tek ekranda denendi |
| Windows'u gerçekten yeniden başlatıp grupları yeniden oluşturma | Bir kez çalıştığı görüldü: yeniden başlatmanın ardından uygulamalar açıldı ve grupları geri geldi. Tekrarlanmadı. TabSpace'in Windows ile başlatılması denenmedi |
| Bir grubu simge durumuna küçültme | Bir bilgisayarda günlük kullanımda çalışıyor. Son düzeltme olası, ancak kesin değil |
| Windows güncellemesi | Grupları başka alana taşıma işlemi Windows'un belgelenmemiş bileşenlerine bağlıdır. Bunlar değişirse taşıma durur ancak sekmeler çalışmaya devam eder |
| TabSpace ve gözcü işlemin aynı anda sonlandırılması | `restore-windows.cmd` dosyasını çalıştırana veya programı yeniden başlatana kadar pencereler ekran dışında kalabilir |
| Başlat menüsü açılır açılmaz | Saniyenin onda biri geçmeden bir sekmeye tıklarsanız tıklamayı menü alabilir |
| Tek gölge (başlangıçta açık), kendi boyutunu koruyan sekmeler | Yalnızca tek ekranda, test pencereleriyle denendi. Gösterilmeyen sekmeler ekranların dışında bekler: görev çubuğu veya uygulamanın kendisi sekmeyi orada kapatırsa uygulama bir sonraki sefer görünmeyen bir yerde açılabilir. Bunun yerine sekme çubuğundan kapatın |
| Ekranlara özel alanlar açıkken TabSpace'in çökmesi | Test 5 denemenin yalnızca 2'sinde başarılı oldu, nedeni bilinmiyor ve o zamandan beri yinelenmedi: iki ekran gerektirir. Bir pencere görünmez kalırsa [kurtarma kılavuzunu](RECOVERY.md) izleyin |
| `+` ile grupta uygulama açma | Testlerde bir kez pencere grubun dışında açıldı. Nedeni bilinmiyor |
| Sekme çubuğunun 0,2 sn gecikmesi | Bir kez görüldü, tekrarlanmadı. Nedeni bilinmiyor |
| Dört veya daha çok bölmeli görünümü hızla yeniden boyutlandırma | Ayırıcıların yanında kısa süreliğine arka plan (dört bölmeyle karelerin %13’ünde, sekiz bölmeyle %32’sinde), yavaş yenilenen uygulamalarda boş alanlar görünür |
| Bir klasörün sekmesine bırakılan dosyalar | Yalnızca tek bir bilgisayarın Dosya Gezgini ile denendi. Klasör bulunamazsa hiçbir şey olmaz ve dosyalar yerinde kalır |
| İç içe bölmeler, yığınlar, kural koşulları, birden çok hareketten oluşan el hareketleri | Yalnızca test pencereleriyle, tek bir ekranda denendi |
| Tam ekran oyun | TabSpace oyuna dokunmaz. Hile koruması olan oyunlar denenmedi |
| Kendi alanında tam ekran tarayıcı | Chrome, Edge veya Firefox ile denenmedi. VS Code içinde bir video denendi |
| Ekran Okuyucusu ve diğer ekran okuyucular | Çubuk tek bir metin olarak okunur. Mission Control görünümünde yalnızca seçili öğe okunur |

## Başlangıçta kapalı özellikler

Bu özellikler Windows'un çalışma biçimini değiştirir veya daha az denenmiştir. Siz açana kadar kapalıdırlar ve [her birini yeniden kapatabilirsiniz](RECOVERY.md#denetimi-windowsa-geri-verme).

- **Ekran alanları** ve **tam ekran uygulamaların alanları** deneyseldir. Windows bu özellikleri sunmadığından TabSpace pencereleri ekranların dışına taşıyarak aynı etkiyi sağlar. Windows görev çubuğu ve Alt+Tab tüm pencereleri göstermeye devam eder. Ekran bağlantısı fiziksel olarak kesilmedi, yalnızca benzetim yapıldı.
- **Sanal makineler** program adına göre tanınır. **Gerçek bir VirtualBox, VMware, Hyper-V makinesi veya uzak oturum denenmedi.**
- **Alt+Tab** denetiminin TabSpace'e verilmesi ve görev çubuğunda **her grup için bir düğme**.
- Köşeler, kenarlar, hareketler, otomatik kurallar ve Windows ile başlatma.
- **Her sekme kendi boyutunu korur**.

## Başlangıçta açık, ancak az denenmiş

- **Ekranı Kapla düğmesinin üzerine gelince gösterilen düzenler**: Windows 11 düzenleri deneyseldir. TabSpace düzenleri şuradan seçilebilir: **Ayarlar** > **Görünüm**.
- **Grubun çevresinde tek gölge tut**, **Dosyaları bir klasörün sekmesine bırak**: **Ayarlar** > **Gruplar**.

## Bilinçli sınırlar

- **Yönetici olarak çalışan uygulamalar**: Windows, TabSpace'in bunların pencerelerini taşımasına izin vermediği için bu uygulamalar atlanır.
- Windows'un Snap Assist özelliği gruptaki diğer sekmeleri de önerir.
- Çalışma profili aynı tarayıcının iki penceresini ayırt edemez. İşlemden önce bunu bildirir.

## Diller

Arabirim İngilizce olarak ve yirmi çeviriyle sunulur. Çeviriler otomatik olarak kontrol edildi ve bir bilgisayarda görüntülendi ancak **henüz bu dilleri ana dili olarak konuşan kişilerce okunmadı**. [Düzeltmelerinizi bekliyoruz](../../../TRANSLATING.md). Tuş adları İngilizce kalır. Arapçada arabirim sağdan sola yerleştirilir; bu yalnızca test pencereleriyle, Arapça klavye olmadan denendi.

## Daha fazla bilgi

[Uygulamalara göre uyumluluk](../../COMPATIBILITY.md) · [Durum ve öncelikler](../../STATUS.md) · [Ölçümler](../../BENCHMARKS.md)
