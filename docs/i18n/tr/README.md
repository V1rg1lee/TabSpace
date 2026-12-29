<!-- Translation of README.md, version 4128d425d43a. The English page prevails. -->
<p align="center"><img src="../../../assets/tabspace.svg" alt="TabSpace logosu" width="104"></p>

<h1 align="center">TabSpace</h1>

<p align="center"><b>Windows masaüstünüzü düzenleyin.</b><br>
Farklı uygulamalardan sekmeler, bölünmüş görünüm, Mission Control ve her ekran için ayrı alanlar. Hepsi Windows için geliştirilmiş küçük bir programda.</p>

<p align="center"><a href="https://github.com/V1rg1lee/TabSpace/releases/tag/v0.6.1-alpha.1"><img alt="TabSpace 0.6.1-alpha.1 sürümünü indir" src="https://img.shields.io/badge/Download-v0.6.1--alpha.1-brightgreen?style=for-the-badge"></a>
<a href="https://github.com/V1rg1lee/TabSpace"><img alt="GitHub’da TabSpace’e yıldız ver" src="https://img.shields.io/badge/Star-on%20GitHub-4257C9?style=for-the-badge&amp;logo=github"></a></p>

<p align="center">
<a href="QUICKSTART.md#gereksinimler"><img alt="64 bit Windows 11" src="https://img.shields.io/badge/Windows%2011-x64-4257C9"></a>
<a href="../../../ARCHITECTURE.md"><img alt="Rust ile yazıldı" src="https://img.shields.io/badge/Rust-native-4257C9"></a>
<a href="../../../LICENSE"><img alt="MIT lisansı" src="https://img.shields.io/badge/license-MIT-2F6F7E"></a>
<a href="KNOWN-ISSUES.md"><img alt="Alfa sürümü" src="https://img.shields.io/badge/state-alpha-B3541E"></a>
</p>

<p align="center">
<a href="#programı-indirin"><b>İndir</b></a> · <a href="QUICKSTART.md"><b>Hızlı başlangıç</b></a> · <a href="USER_GUIDE.md"><b>Kullanım kılavuzu</b></a> · <a href="KNOWN-ISSUES.md">Bilinen sorunlar</a> · <a href="#diğer-kaynaklar">Tüm kılavuzlar</a>
</p>

<!-- languages: links to the translated README that exist, and nothing else. The translations do not follow this part. -->
<p align="center"><a href="../../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../zh-CN/README.md">简体中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../de/README.md">Deutsch</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ko/README.md">한국어</a> · <a href="../nl/README.md">Nederlands</a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ru/README.md">Русский</a> · <a href="../pl/README.md">Polski</a> · Türkçe · <a href="../it/README.md">Italiano</a> · <a href="../vi/README.md">Tiếng Việt</a> · <a href="../id/README.md">Bahasa Indonesia</a> · <a href="../uk/README.md">Українська</a> · <a href="../th/README.md">ไทย</a> · <a href="../hi/README.md">हिन्दी</a></p>
<!-- end of the languages -->

![Gösterim: Gruba bırakılan terminal sekmeye dönüşüyor, iki sekme yan yana gösteriliyor, Mission Control üzerinden bir pencere başka alana taşınıyor, iki ekranda bağımsız olarak alan değiştiriliyor, tam ekran video kendi alanında kalıyor ve kayıtlı bir çalışma profili komut paletinden geri yükleniyor](../../images/tabspace.gif)

*Programın iki ekranda gerçek hızında çalışması. [Videoyu izleyin](../../images/tabspace.mp4).*

On pencere açık ama aradığınız pencere hep arkada kalıyor. TabSpace, birlikte kullandığınız pencereleri **farklı uygulamalara ait olsalar bile** tek bir sekme çubuğunda toplar. Düzenleyiciyi, terminali ve belgeleri birlikte taşıyabilir, boyutlarını değiştirebilir veya başka bir alana götürebilirsiniz. İstediğiniz pencereyi adıyla bulabilir ya da tümünü tek ekranda görebilirsiniz.

- **Pencereleriniz her zamanki gibi çalışır.** TabSpace pencerelere kod eklemez, başka bir programa bağlanmaz ve yönetici olarak çalışmaz. TabSpace'ten çıktığınızda pencereler yerlerine döner.
- **Az kaynak kullanır.** Rust ile yazılmış 2 MB boyutunda tek bir programdır. Bir grup açıkken yaklaşık 7 MB özel bellek kullanır. Boştayken ölçülebilir bir işlem yükü oluşturmaz. [Ölçümler](#kaynak-kullanımı).
- **Her şey bilgisayarınızda kalır.** Yönetici hakları veya hesap gerekmez. Ağ kodu ve telemetri içermez. Taşınabilir sürüm kurulum gerektirmez.

> **Alfa sürümü.** Yalnızca bir bilgisayarda denendi. Önce nasıl çıkacağınızı öğrenin. **`Ctrl+Alt+Shift+Q`** tüm pencereleri yerlerine geri getirir ve programı kapatır.
> Ardından [bilinen sorunları](KNOWN-ISSUES.md) okuyun.

## Programı indirin

64 bit Windows 11 gerekir. Yönetici hakları veya ek bileşen gerekmez.

[Sürümler sayfasından](https://github.com/V1rg1lee/TabSpace/releases) aşağıdaki iki dosyadan birini indirin. İkisi de aynı programları içerir.

- **Kurulum dosyası** `TabSpace-<version>-win-x64-setup.exe` yalnızca sizin için kurulum yapar. Kısayolları ve seçenekleri belirleyebilir, ayarlarınızı koruyarak güncelleme yapabilir ve programı tamamen kaldırabilirsiniz.
- **Taşınabilir sürüm** `TabSpace-<version>-win-x64-portable.zip`. Arşivi kendi klasörlerinizden birine çıkarın ve `tabspace.exe` dosyasını çalıştırın.

İki dosya da henüz imzalanmadığından Windows bilinmeyen yayımcı uyarısı verebilir. [Hızlı başlangıç](QUICKSTART.md) kılavuzunda dosya doğrulama dahil tüm adımlar açıklanır. [Sürüm seçimi, güncelleme ve kaldırma](INSTALL.md)

**Kaynak koddan derleme.** Git, Rust 1.88 veya üzeri ve Visual Studio C++ araçları yüklüyse şu komutları çalıştırın:

```powershell
git clone https://github.com/V1rg1lee/TabSpace.git
cd TabSpace
powershell -ExecutionPolicy Bypass -File .\build.ps1
.\tabspace.exe
```

Saatin yanında bir simge belirir.

## Neler yapabilirsiniz?

### Farklı uygulamalardan sekmeler

`Ctrl+Alt+G` pencereleri aynı çubukta toplar. Pencere eklemek için çubuğa bırakın. Ayırmak için sekmeyi çubuğun dışına sürükleyin. Sekmeleri sabitleyebilir, adlandırabilir, renklendirebilir ve sıralayabilirsiniz. Önizleme için işaretçiyi sekmenin üzerinde bekletin. Birkaç sekmeyi seçip birlikte taşıyabilirsiniz. Yönetici olarak çalışan uygulamalar gruba alınmaz. [Sekmeler](../../TABS.md)

![Düzenleyici ve geçmiş pencerelerinin bulunduğu grubun çubuğuna bırakılan terminal. Bilgi kartı nereye ekleneceğini gösteriyor](../../images/real-tabs.png)

### Bölünmüş görünüm

Bir grupta iki ila dört sekmeyi yan yana veya alt alta gösterin. Boyutları ayarlamak için ayırıcıları sürükleyin. Grubu yine bir bütün olarak taşıyabilirsiniz. [Bölünmüş görünüm](../../LAYOUTS.md)

![Düzenleyici ve terminal aynı sekme çubuğunun altında yan yana](../../images/real-split.png)

### Mission Control

`Ctrl+Alt+M` ile tüm alanları, grupları ve pencereleri canlı önizlemeleriyle birlikte tek ekranda görün. Aramak için yazın veya bir grubu başka bir alana sürükleyin. [Mission Control ile yapabilecekleriniz](USER_GUIDE.md#mission-control)

| Her şey tek ekranda | Bir alandan diğerine |
|---|---|
| ![Mission Control görünümünde üstte alanlar, altta bir grup ve bir pencere](../../images/real-mission.png) | ![Başka bir alana taşınan pencere ve hedefini gösteren bilgi kartı](../../images/real-mission-drag.png) |

### Her ekran için ayrı alanlar

Windows, masaüstünü tüm ekranlarda aynı anda değiştirir. Bu seçenekle **bir ekranda başka bir alana geçerken diğer ekrandaki alanı koruyabilirsiniz**. Bu deneysel özellik başlangıçta kapalıdır. [Kılavuz ve sınırlamalar](../../SCREEN-SPACES.md)

![Ana ekran “Research” alanına geçti, diğer ekran değişmedi](../../images/real-screens.png)

|  | Windows masaüstleri | Ekran alanları |
|---|---|---|
| Kim oluşturur? | Windows oluşturur. TabSpace grupları masaüstleri arasında taşır | TabSpace, Windows masaüstlerinden bağımsız olarak oluşturur |
| Geçiş | Tüm ekranlarda birlikte | Her ekranda ayrı ayrı veya ekranları eşleştirirseniz birlikte |
| Geçiş yöntemleri | Dört parmak hareketi, `Win+Ctrl+arrows`, Görev Görünümü | Mission Control, komut paleti, seçtiğiniz kısayollar veya hareketler |
| Windows görev çubuğu ve Alt+Tab | Geçerli masaüstünün pencerelerini listeler | Tüm pencereleri listeler. Bir pencere seçtiğinizde o pencerenin alanına geçersiniz |

### Çalışma profilleri

Bir projenin gruplarını, pencere konumlarını ve düzenlerini ad vererek kaydedin, başka bir gün geri yükleyin. TabSpace önce nelerin taşınacağını gösterir. Eksik uygulamaları yalnızca isterseniz başlatır. Hiçbir pencereyi kapatmaz. İşlemi geri alabilirsiniz. [Çalışma profilleri](../../WORKSPACES.md)

![Pencereler taşınmadan önce geri yüklemenin neleri değiştireceğini gösteren önizleme](../../images/real-workspace.png)

### Her şey klavyeden

`Ctrl+Alt+P` ile komutları, sekmeleri, grupları, alanları ve çalışma profillerini adlarıyla bulabilirsiniz. `Ctrl+Alt+S` gruplar ve pencereler arasında geçiş yapar. Tüm kısayolları değiştirebilirsiniz. Betikler için [komut satırı](../../CLI.md) da vardır. [Komutlar](../../COMMANDS.md)

| Komut paleti | Kısayollar |
|---|---|
| ![Komut paletinde adıyla bulunan kayıtlı çalışma profili](../../images/real-palette.png) | ![Tüm kısayolların değiştirilebildiği sayfa](../../images/shortcuts-light.png) |

### İsteğe bağlı özellikler

Siz açana kadar kapalıdırlar. Her birinin önceki ayara dönmek için bir düğmesi vardır.

- **`Alt+Tab` ile gruplar arasında geçiş** ve **görev çubuğunda her grup için bir düğme**. [Kılavuz](../../INTEGRATION.md)
- **Ekran köşeleri ve kenarları, fare hareketleri**. [Giriş yöntemleri](../../INPUTS.md), [dokunmatik yüzey](../../GESTURES.md)
- Yeni pencereler için **kurallar**. Örneğin, “Terminalleri *Development* grubuna ekle”. [Kurallar](../../WORKSPACES.md)
- Sanal makineler dahil **tam ekran uygulamalar için ayrı bir alan**. **Gerçek bir sanal makinede denenmedi**, yalnızca benzetim yapıldı. [Ayrıntılar](../../VIRTUAL-MACHINES.md)

## Dört temel kavram

|  |  |
|---|---|
| **Sekme** | Sekme çubuğunda gösterilen tek bir pencere |
| **Grup** | Aynı sekme çubuğunu paylaşan ve birlikte taşınan pencereler |
| **Alan** | Grupların ve pencerelerin bulunduğu yer. Bir Windows masaüstü veya [tek bir ekrana ait alan](../../SCREEN-SPACES.md) olabilir |
| **Çalışma profili** | Daha sonra geri yüklemek için ad vererek kaydettiğiniz düzeni içeren dosya. Pencerelerin bulunduğu bir yer değildir |

## Sorun çıkarsa

TabSpace bir sekmeyi gösterirken grubun diğer pencerelerini **ekranların hemen dışında** tutar. Bunları kapatmaz, simge durumuna küçültmez veya gizlemez. Bu nedenle nasıl geri getireceğinizi bilmeniz önemlidir.

|  |  |
|---|---|
| Programdan çıkarsanız veya `Ctrl+Alt+Shift+Q` tuşlarına basarsanız | Tüm pencereler geri gelir |
| TabSpace çökerse | Gözcü işlem adı verilen ikinci bir işlem pencereleri birkaç saniye içinde yerlerine taşır |
| İkisi aynı anda durursa | Pencereler `restore-windows.cmd` dosyasına çift tıklayana veya TabSpace'i yeniden başlatana **kadar** ekran dışında kalabilir |

Bu durumlar tek bir bilgisayarda, test için oluşturulan pencerelerle sınandı. Hiçbir program bundan fazlasını garanti edemez. Çalışmanızı her zamanki gibi kaydedin. [Adım adım kurtarma](RECOVERY.md)

## Kaynak kullanımı

28 Aralık 2026'da tek bilgisayarda üç pencereli tek grupla ölçüldü. Her program sırayla ikişer kez çalıştırıldı.

|  | TabSpace 0.5.4 | WindowTabs 2026.11.20 |
|---|---|---|
| Özel bellek | 6,7 / 6,8 MB | 39,1 / 39,4 MB |
| Sekmeye tıkladıktan sonra pencerenin etkinleşme süresi (medyan) | 9,5 / 9,0 ms | 25,7 / 26,0 ms |
| Sekmeye tıkladıktan sonra görüntünün değişme süresi (medyan) | 45,7 / 45,7 ms | 177 / 175 ms |
| Bölünmüş görünümde bir bölmenin başlık çubuğundan sürüklerken bölmeler arasındaki uzaklık, 95. yüzdelik dilim | 22 / 22 px | **14 / 14 px** |

Sonuçları değerlendirirken bunların önceki bir sürüme ait olduğunu unutmayın. 0.6.1-alpha.1 [yalnızca 0.6.0 ile karşılaştırıldı](../../BENCHMARKS.md#languages-061-alpha1) (7,0 MB, görüntü değişimine kadar 47,5 ve 48,3 ms). [WindowTabs](https://github.com/leafOfTree/WindowTabs) uygulamasında TabSpace'te olmayan özellikler vardır. Bellek kullanımına .NET çalışma zamanı da dahildir. Başka bir bilgisayarda farklı sonuçlar alırsınız. [Yöntem ve tüm sonuçlar](../../BENCHMARKS.md)

## Diğer kaynaklar

| Kullanım |  |
|---|---|
| Başlangıç | [Hızlı başlangıç](QUICKSTART.md) · [Kurulum, güncelleme ve kaldırma](INSTALL.md) · [Kullanım kılavuzu](USER_GUIDE.md) · [Kurtarma](RECOVERY.md) · [Bilinen sorunlar](KNOWN-ISSUES.md) |
| Düzenleme | [Sekmeler](../../TABS.md) · [Bölünmüş görünüm](../../LAYOUTS.md) · [Çalışma profilleri ve kurallar](../../WORKSPACES.md) · [Ekran alanları](../../SCREEN-SPACES.md) · [Sanal makineler](../../VIRTUAL-MACHINES.md) |
| Denetim | [Komutlar](../../COMMANDS.md) · [Kısayollar, köşeler ve kenarlar](../../INPUTS.md) · [Dokunmatik yüzey](../../GESTURES.md) · [Geçiş menüsü, Alt+Tab ve görev çubuğu](../../INTEGRATION.md) · [Komut satırı](../../CLI.md) |

| Proje hakkında |  |
|---|---|
| Durum | [Güncel durum](../../STATUS.md) · [Uyumluluk](../../COMPATIBILITY.md) · [Ölçümler](../../BENCHMARKS.md) · [Alfa sürümüne hazırlık](../../READINESS.md) |
| İşleyiş | [Mimari](../../../ARCHITECTURE.md) · [Çalışma profillerinin biçimi](../../PROFILES.md) |
| Gelişim | [Yol haritası](../../../ROADMAP.md) · [Değişiklik günlüğü](../../../CHANGELOG.md) |

## Katkıda bulunun

[Sorun veya öneri bildirin](https://github.com/V1rg1lee/TabSpace/issues/new/choose) · [Katkı, derleme ve test](../../../CONTRIBUTING.md) · [Güvenlik sorunu bildirin](../../../SECURITY.md)

**Çeviriye katılın.** Arabirim İngilizce yazılır. Diğer dillerin her biri için tek bir metin dosyası yeterlidir. Yeniden derleme gerekmez. [Çeviri kılavuzu](../../../TRANSLATING.md)

## Lisans

[MIT](../../../LICENSE) lisansı, telif hakkı bildirimini koruyarak programı özgürce kullanmanıza, değiştirmenize ve paylaşmanıza izin verir. Garanti verilmez. Yürütülebilir dosyalarda yer alan üçüncü taraf bileşenleri için [bildirimlere](../../../THIRD-PARTY-NOTICES.txt) bakın.
