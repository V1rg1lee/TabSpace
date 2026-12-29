; Texts of the installer of TabSpace that Inno Setup does not have. English is the reference: see TRANSLATING.md.
; A translation is a copy of this file named after the language, such as fr.isl, in UTF-8. Names on the left never change.
; %1 is replaced: keep it. %n is a new line.

[CustomMessages]
PresetTitle=Выберите начальные настройки
PresetAbout=Каждый параметр можно изменить на следующей странице, а после установки — в меню TabSpace.
PresetStandard=Стандартные (рекомендуется)%nВкладки, разделённый вид, Mission Control и сочетания клавиш. Alt+Tab и панель задач работают как обычно в Windows.
PresetEnhanced=Расширенные%nТе же функции, но Alt+Tab показывает группы, а на панели задач у каждой группы одна кнопка.

LanguageTitle=Язык TabSpace
LanguageAbout=Он может отличаться от языка программы установки. Его можно изменить в любой момент.

GroupShortcuts=Ярлыки:
TaskStartMenu=В меню «Пуск», включая ярлык для возврата окон на место
TaskDesktop=На рабочем столе
GroupWindows=Интеграция с Windows. Каждый пункт можно отключить в меню TabSpace:
TaskStartup=Запускать TabSpace при входе в систему
TaskAltTab=Показывать группы TabSpace в Alt+Tab
TaskTaskbar=Одна кнопка на панели задач для каждой группы
GroupExperimental=Экспериментальные функции:
TaskScreenSpaces=Свои пространства для каждого экрана

ShortcutRecovery=Вернуть окна на место (TabSpace)
Launch=Запустить TabSpace

MemoLanguage=Язык TabSpace:
MemoRunning=Программа TabSpace запущена
MemoRunningText=Прежде чем что-либо изменится, TabSpace вернёт все окна на место и завершит работу.
MemoOther=Запущена другая копия TabSpace
MemoOtherText=%1%nОна вернёт все окна на место и завершит работу. Эта копия и её настройки останутся в прежней папке. У новой копии будут свои настройки.
MemoStartup=Запуск вместе с Windows
MemoStartupText=Сейчас вместе с Windows запускается другая копия. Вместо неё будет запускаться эта:%n%1

FolderPortable=В этой папке уже есть переносная копия TabSpace. Выберите другую папку. Переносная копия останется без изменений.
FolderOther=TabSpace уже установлена в другой папке:%n%n%1%n%nЧтобы сменить папку, сначала удалите установленную версию.
FolderProtected=TabSpace хранит настройки рядом с программой. В эту папку записывать нельзя. Выберите папку, доступную вам для записи.

NotStopped=TabSpace всё ещё работает. Ничего не изменено.%n%nВ меню значка рядом с часами выберите «Восстановить всё и выйти», затем повторите попытку.
NotRestored=Возможно, не все окна вернулись на место. Ничего не изменено.%n%nЗапустите TabSpace, выйдите с помощью Ctrl+Alt+Shift+Q и повторите попытку. Вернуть окна на место можно и с помощью файла:%n%n%1

UninstallSettings=Удалить также настройки, группы и рабочие профили?%n%nВыберите «Нет», чтобы сохранить их для следующей установки. Они находятся здесь:%n%1
