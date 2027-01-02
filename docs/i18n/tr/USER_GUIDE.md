<!-- Translation of docs/USER_GUIDE.md, version 64f2028cc31e. The English page prevails. -->
# Kullanım kılavuzu

Fare, klavye ve ayarlarla yapabilecekleriniz. İlk adımlar için [Hızlı başlangıç](QUICKSTART.md), sorun yaşarsanız [Kurtarma](RECOVERY.md) bölümüne bakın.

**Yeni misiniz?** TabSpace ilk açılışta bir tur önerir. Yeniden başlatmak için: saatin yanındaki simge > **Ayarlar** > **Genel** > **Tura katıl**.

## Sekmeler ve gruplar

| Eylem | Sonuç |
|---|---|
| **`Ctrl+Alt+P`** | [Komut paleti](#komutlar-ve-kısayollar). Yapmak istediğiniz işlemi veya gitmek istediğiniz yeri yazın |
| `Ctrl+Alt+G` | Gruplanacak pencereleri seçebilirsiniz (ok tuşları, Space, Enter, Escape)  |
| `Ctrl+A` | Listede gruplanabilen tüm pencereleri seçer. Görmek için kaydırmanız gereken pencereler de seçilir. Bir pencerenin seçimini kaldırmak için tıklayın veya Space tuşuna basın. |
| Sekme çubuğunda boş bir yere çift tıklayın | Grup ekranı kaplar veya önceki boyutuna döner |
| İşaretçiyi çubuktaki ekranı kaplama düğmesinde bekletin | Tüm grup için Windows 11 veya TabSpace düzenlerinden bir yer seçme. Önceden basılı tutulan `Shift` diğerlerini gösterir |
| Sekmeye tıklayın veya `Ctrl+Alt+→` / `Ctrl+Alt+←` tuşlarına basın | Sekme değişir |
| Sekmeyi sürükleyin veya `Ctrl+Alt+Shift+→` / `←` tuşlarına basın | Sekme çubukta yer değiştirir |
| Sekmeyi **başka bir çubuğa** bırakın | Sekme o gruba taşınır |
| Sekmeyi **grupsuz bir pencerenin başlık çubuğuna** bırakın | O pencereyle yeni bir grup oluşur |
| Sekmeyi kendi penceresinin üzerinde bir kenara yakın tutun | [Bölünmüş görünüm](../../LAYOUTS.md). Birkaç sekme aynı anda görünür |
| Sekmeyi **başka bir yere** bırakın | Yeniden ilk boyutunda ayrı bir pencere olur |
| Pencerenin başlık çubuğunu veya sekme çubuğunun boş kısmını sürükleyin | Grubun tamamı taşınır |
| Grubu başka bir çubuğa bırakın | İki grup birleşir |
| Pencereyi sekme çubuğuna veya `+` düğmesine bırakın | İşaretin gösterdiği yere eklenir |
| Sürüklerken `Escape` tuşuna basın veya sağ tıklayın | İşlem iptal edilir, hiçbir şey değişmez |
| Grup adına çift tıklayın | Adı değiştirebilirsiniz. İlk kez ad vermek için bir sekmeye sağ tıklayın |
| İşaretçiyi etkin olmayan bir sekmede bekletin | Pencerenin önizlemesi görünür |
| Dolu çubuğun sonundaki oka tıklayın veya `Ctrl+Alt+↓` tuşlarına basın | Tüm sekmeler listelenir. Fare tekerleği çubuğu kaydırır |
| `×` düğmesine veya farenin orta düğmesine tıklayın | Uygulamaya kapatma isteği gönderilir |
| Çubuğun boş kısmını ekranın üst, sol veya sağ kenarına sürükleyin | Grup ekranı kaplar veya ilgili yarıya yerleşir |
| `Ctrl` veya `Shift` tuşunu basılı tutarak tıklayın | Birden çok sekmeyi birlikte taşımak, sabitlemek veya kapatmak için seçebilirsiniz |
| Sekmeye çift tıklayın | Sekmeye ad verebilirsiniz |
| `+` düğmesine sağ tıklayın | Grupta uygulama açabilirsiniz |
| `…` öğesine tıklayın | grubun başlıca işlemleri: pencere ayır, adlandır, sırala, büyüt, dağıt |
| Seçili sekmelere sağ tıklayın > *Sekme yığını* | Sekmeler tek bir ad altında toplanır: bir [yığın](../../TABS.md#stacks-tabs-folded-into-one). Daraltmak veya genişletmek için ada tıklayın |
| Dosya sürüklerken bir sekmenin üzerinde bekleyin | Dosyayı bırakabileceğiniz pencere görünür. Dosya, bir Gezgin penceresinin sekmesine [hemen bırakılabilir](../../TABS.md#carry-a-file-to-a-tab) |
| Sekmeye sağ tıklayın | Diğer seçenekler açılır: sabitleme, renk, sıralama, birden çok pencereyi kapatma, çubuğun konumu ve boyutu, her zaman üstte tutma, alanlar… |
| **`Ctrl+Alt+M`** veya simgenin menüsü | [Mission Control](#mission-control) |
| **`Ctrl+Alt+S`** | [Geçiş menüsü](../../INTEGRATION.md). Gruplar ve pencereler son kullanılandan başlayarak listelenir |
| `Ctrl+Alt+↑` veya simgenin menüsü | Alan listesi |
| Simgeye sağ tıklayın | [Çalışma profilleri ve kurallar](../../WORKSPACES.md), ayarlar, son dağıtılan grubu geri yükleme |
| **`Ctrl+Alt+Shift+Q`** | **Tümünü geri yükle ve çık** |

**[Ayrıntılı sekme kılavuzu](../../TABS.md)** · [Bölünmüş görünüm](../../LAYOUTS.md)

| Sekmenin üzerinde bekleyerek önizleme | Sekmeyi başka çubuğa bırakma |
|---|---|
| ![Arka plandaki sekmenin önizlemesi](../../images/preview-dark.png) | ![Bir gruptan diğerine taşınan sekme ve hedefini gösteren bilgi kartı](../../images/move-dark.png) |

Sürükleme sırasında işaretçiyi izleyen küçük bir kart, fare düğmesini bıraktığınızda ne olacağını gösterir. O zamana kadar hiçbir şey değişmez.

Bir grubu taşırken veya boyutunu değiştirirken yalnızca etkin pencere görünür. Diğerleri ekranların dışında bekler. Başlangıçta olduğu gibi grubun çevresinde tek gölge varsa sürekli orada beklerler.

## Kavramlar

|  |  |
|---|---|
| **Sekme** | Sekme çubuğunda gösterilen tek bir pencere |
| **Grup** | Aynı sekme çubuğunu paylaşan ve birlikte taşınan pencereler |
| **Yığın** | Bir grubun tek bir ad altında toplanmış birkaç sekmesi |
| **Alan** | Grupların ve pencerelerin bulunduğu yer. Bir Windows sanal masaüstü veya [ilgili seçeneği](../../SCREEN-SPACES.md) açtığınızda TabSpace'in her ekran için oluşturduğu alanlardan biri olabilir |
| **Çalışma profili** | [Daha sonra geri yüklemek](../../WORKSPACES.md) için ad vererek kaydettiğiniz düzeni içeren dosya. Pencerelerin bulunduğu bir yer değildir |

## Mission Control

`Ctrl+Alt+M` her şeyi tek ekranda gösterir. Üstte alanlar, altta seçilen alanın grupları, bunların sekmeleri ve herhangi bir gruba ait olmayan pencereler yer alır. Önizlemeler canlıdır.

![Mission Control görünümünde üstte alanlar, altta iki sekmesi görünen bir grup ve ayrı bir pencere](../../images/real-mission.png)

| Eylem | Sonuç |
|---|---|
| Yazmaya başlayın | Tüm alanlarda uygulama, başlık, grup veya alan adına göre arama yapılır. `Enter` ilk sonuca gider |
| Ok tuşları, `Tab`, `Enter` | Alan, kart veya sekme seçip oraya gidebilirsiniz |
| Alana tıklayın | O alana geçmeden içeriğini görebilirsiniz. İkinci tıklamada alana geçersiniz |
| Karta veya sekmeye tıklayın | Pencereye kendi alanında geçersiniz |
| Grubu bir alana veya `+` düğmesine sürükleyin | Grup o alana veya yeni bir alana taşınır |
| Sekmeyi veya pencereyi bir gruba, pencereye, alana veya boş bir yere sürükleyin | Sırasıyla gruba katılır, yeni grup oluşturur, taşınır veya gruptan ayrılır |
| Sürüklerken bir alanın üzerinde bekleyin | Alanın kartları görünür. Öğeyi bunlardan birine bırakabilirsiniz |
| Sekmeyi kartında sürükleyin veya `Ctrl+←` / `Ctrl+→` tuşlarına basın | Sekmelerin sırası değişir |
| Grubu başka bir gruba veya pencereye sürükleyin | Tek grupta birleşirler |
| `Ctrl+S`, `Ctrl+O` | İlki seçilen alanı [çalışma profili](../../WORKSPACES.md) olarak kaydeder, ikincisi çalışma profillerini açar |
| `Ctrl` veya `Shift` tuşuyla tıklayın ya da `Space` tuşuna basın | Birden çok pencereyi seçip birlikte sürükleyebilirsiniz |
| Sekmeye sağ tıklayın veya `Shift+F2` tuşlarına basın | İlki sekme menüsünü açar, ikincisi sekmeye ad vermenizi sağlar |
| `F2`, iki kez `Delete` | İlki alanı veya grubu yeniden adlandırır, ikincisi boş ve ekranda görünmeyen alanı kaldırır |
| `Escape` | Her basışta sırasıyla sürükleme iptal edilir, arama temizlenir ve görünüm değişiklik yapılmadan kapanır |

| Pencereyi başka bir alana taşıma | İki grubu birleştirme |
|---|---|
| ![Başka bir alana taşınan pencere ve hedefini gösteren bilgi kartı](../../images/real-mission-drag.png) | ![Başka bir gruba sürüklenen grup](../../images/mission-control-join-light.png) |

Mission Control işaretçinin bulunduğu ekranda açılır. Kapatıldığında arka planda çalışmaz. Ekran görüntüsü almayı engelleyen uygulamalar için önizleme yerine uygulamanın simgesi gösterilir. Bunları diğer uygulamalar gibi açabilirsiniz. Mission Control görünümünü üç parmakla açmak için [Hareketler](../../GESTURES.md) bölümüne bakın.

## Komutlar ve kısayollar

- Komut paleti komutları, açık sekmeleri, grupları, alanları ve kayıtlı çalışma profillerini bulur. [Tüm komutlar](../../COMMANDS.md).
- Simgenin menüsünden **Ayarlar** > **Klavye kısayolları** seçeneğini kullanarak istediğiniz kısayolu değiştirin veya çalışma profiline, alana ya da gruba kısayol atayın. Çakışmalar kaydetmeden önce gösterilir.
- **Ayarlar** > **Köşeler, kenarlar ve hareketler** ile fareyle çalıştırılacak komutları ve istisna tanımlanacak uygulamaları seçin. Başlangıçta tüm eylemler kapalıdır. [Kılavuz](../../INPUTS.md).
- TabSpace çalışırken bir terminalden veya betikten `.\tabspace-cli.exe tabs next` komutunu çalıştırabilirsiniz. [Komut satırı](../../CLI.md).

## Alanlar

Dört parmak hareketi, `Win+Ctrl+arrows` ve Görev Görünümü her zamanki gibi çalışır. Gruplar ve sekme çubukları masaüstleriyle birlikte değişir. Listede bir alana geçmek için ok tuşlarını ve Enter tuşunu kullanın, bir rakama basın veya alana tıklayın. `F2` ile adını değiştirebilir, son satırdan yeni alan oluşturabilirsiniz.

Taşınan grubun pencereleri, adı, konumu ve etkin sekmesi korunur. Siz bulunduğunuz alanda kalırsınız. Bunu `follow-moved-group` ile değiştirebilirsiniz. Görev Görünümü'nden başka yere taşınan pencere grubundan ayrılır. Tüm masaüstlerinde gösterilen bir pencere grupla birlikte taşınamadığından o da gruptan ayrılır.

TabSpace yalnızca siz istediğinizde masaüstü oluşturur, adını değiştirir veya başka bir masaüstüne geçer. Masaüstünü yalnızca boşsa ve Mission Control üzerinden kaldırabilirsiniz. Bu işlemler Windows'un belgelenmemiş arabirimlerini kullanır. Bir güncelleme bunları bozarsa taşıma ve oluşturma durur ancak sekmeler çalışmaya devam eder.

Her ekranda bağımsız alanlar kullanmak için [Ekran alanları](../../SCREEN-SPACES.md) bölümüne bakın. Bu seçenek varsayılan olarak kapalıdır.

## Ayarlar

Simgeye sağ tıklayın veya başlangıçta okunan `state\settings.txt` dosyasını düzenleyin.

| Anahtar | Değerler | Varsayılan |
|---|---|---|
| `theme` | `system`, `light`, `dark` | `system` |
| `bar` | `normal` (36 px), `compact` (28 px), `icons` | `normal` |
| `bar-side` | `top`, `bottom`, `left`, `right` | `top` |
| `bar-hide` | `never`, `always` (işaretçiyi ince çizginin üzerine getirince çubuk görünür) | `never` |
| `bar-width` | Sol veya sağ çubuğun genişliği, 120 ile 400 arası | `200` |
| `close-button` | `active`, `hover`, `never` | `active` |
| `new-group-size` | `original`, `maximized` | `original` |
| `new-group-order` | `application`, `chosen` | `application` |
| `one-shadow` | `yes`, `no` | `yes` |
| `group-close-button` | `yes`, `no`: *Kapat düğmesi* (**Ayarlar** > **Gruplar**) | `yes` |
| `snap-picker` | `windows`, `tabspace`: *Ekranı Kapla düğmesinin üzerine gelince gösterilen düzenler* | `windows` |
| `folder-drops` | `yes`, `no`: [Dosyaları bir klasörün sekmesine bırak](../../TABS.md#carry-a-file-to-a-tab) | `yes` |
| `own-sizes` | `yes`: her sekme kendi boyutunu korur ve grup, gösterilen sekmenin boyutunu alır; `no` | `no` |
| `regroup` | `applications`, `same-windows`, `no` | `applications` |
| `hotkeys` | `yes`, `no` | `yes` |
| `previews` | `yes`, `no` | `yes` |
| `wrap` | `yes` (son sekmeden sonra ilkine dön), `no` | `yes` |
| `follow-moved-group` | `yes` (grubun taşındığı alana geç), `no` | `no` |
| `restore-spaces` | `yes` (başlangıçta başka alanda bulunan grubu kendi alanına geri taşı), `no` | `no` |
| `mission-control-screen` | `pointer`, `active-window` (Mission Control görünümünün açılacağı ekran) | `pointer` |
| `animations` | `yes`, `no`. Windows animasyonları kapalıysa bunlar da kapalıdır | `yes` |
| `language` | `en`, `system` veya `locales` klasöründeki bir dosyanın dil kodu | `en` |
| `next-tab`, `previous-tab`, `move-tab-right`, `move-tab-left`, `list-tabs`, `new-group`, `spaces`, `mission-control`, `quit` | `Ctrl+Alt+Right` veya `Win+F6` gibi bir kısayol ya da `none` | [Yukarıya](#sekmeler-ve-gruplar) bakın |
| `palette` | Aynı | `Ctrl+Alt+P` |
| `recent-tab`, `tab-menu`, `rename-tab`, `pin-tab`, `show-bar` | Aynı | `none` |
| `tab-keys` | Örneğin `Ctrl+Win` ile 1–9 arasında bir rakama basarak o sekmeye geçin veya `none` seçin | `none` |
| `color` | `program.exe blue`, her program için bir satır | Yok |
| `exclude` | Her satırda bir program adı. Bu programların pencereleri hiçbir zaman gruplanmaz | Yok |
| `bar-theme`, `saved-theme`, `snap-layout` | **Ayarlar** > **Sekme çubuğu temaları**; **Ayarlar** > **Görünüm** > **Özel düzenler** | Yok |
| `switcher`, `alt-tab`, `taskbar-groups`… | [Tümleştirme](../../INTEGRATION.md#in-the-settings-file) bölümüne bakın | Yalnızca geçiş menüsü açık |
| `screen-spaces`… | [Ekran alanları](../../SCREEN-SPACES.md#in-the-settings-file) bölümüne bakın | Kapalı |
| `bind`, `corners`, `edges`, `gesture-keys`, `quiet`… | [Giriş yöntemleri](../../INPUTS.md#in-the-settings-file) bölümüne bakın | Kapalı |

Önizlemeleri doğrudan Windows, pencerenin anlık içeriğinden oluşturur. TabSpace görüntüyü hiçbir zaman almadığından kayıt yapmaz veya dosyaya yazmaz. Ekran görüntüsü almayı engelleyen pencereler için önizleme gösterilmez.

`regroup = applications` ayarıyla ilk pencere artık yoksa (örneğin bilgisayar yeniden başlatıldıktan sonra) aynı programın başka bir penceresiyle grup yeniden oluşturulur. `same-windows` yalnızca hâlâ açık olan pencereleri kabul eder.

**0.1.0 sürümünden geçiş**. `etat\` içindeki ayarlar ve gruplar bir kez okunup `state\` konumuna İngilizce adlarla kopyalanır. Eski klasör korunur, böylece 0.1.0 sürümünü kullanmaya devam edebilirsiniz. [Mimari](../../../ARCHITECTURE.md#data-of-version-010) bölümüne bakın.

## Üç parmakla sekme değiştirme

TabSpace Windows ayarlarını değiştirmez. **Ayarlar > Bluetooth ve cihazlar > Dokunmatik yüzey > Gelişmiş hareketler** yolunu izleyin. Sola kaydırma için `Ctrl+Alt+→`, sağa kaydırma için `Ctrl+Alt+←` kısayolunu kaydedin. Dört parmak hareketlerini değiştirmeyin. Windows bunları masaüstleri arasında geçiş için kullanır. Adımlar ve sınırlamalar için [Hareketler](../../GESTURES.md) bölümüne bakın.
