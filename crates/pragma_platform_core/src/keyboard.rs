//! Keyboard data: physical keys, logical keys, modifiers — raw, without mapping (input maps
//! them).

/// Invokes `$callback!` with every [`KeyCode`](crate::KeyCode) variant name. Backends map their
/// own key codes with it, so the list is written once.
#[doc(hidden)]
#[macro_export]
macro_rules! __for_each_key_code {
    ($callback:path) => {
        $callback! {
            Backquote, Backslash, BracketLeft, BracketRight, Comma, Digit0, Digit1, Digit2, Digit3,
            Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Equal, IntlBackslash, IntlRo, IntlYen,
            KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
            KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Minus, Period,
            Quote, Semicolon, Slash, AltLeft, AltRight, Backspace, CapsLock, ContextMenu,
            ControlLeft, ControlRight, Enter, SuperLeft, SuperRight, ShiftLeft, ShiftRight, Space,
            Tab, Convert, KanaMode, Lang1, Lang2, Lang3, Lang4, Lang5, NonConvert, Delete, End,
            Help, Home, Insert, PageDown, PageUp, ArrowDown, ArrowLeft, ArrowRight, ArrowUp,
            NumLock, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7,
            Numpad8, Numpad9, NumpadAdd, NumpadBackspace, NumpadClear, NumpadClearEntry,
            NumpadComma, NumpadDecimal, NumpadDivide, NumpadEnter, NumpadEqual, NumpadHash,
            NumpadMemoryAdd, NumpadMemoryClear, NumpadMemoryRecall, NumpadMemoryStore,
            NumpadMemorySubtract, NumpadMultiply, NumpadParenLeft, NumpadParenRight, NumpadStar,
            NumpadSubtract, Escape, Fn, FnLock, PrintScreen, ScrollLock, Pause, BrowserBack,
            BrowserFavorites, BrowserForward, BrowserHome, BrowserRefresh, BrowserSearch,
            BrowserStop, Eject, LaunchApp1, LaunchApp2, LaunchMail, MediaPlayPause, MediaSelect,
            MediaStop, MediaTrackNext, MediaTrackPrevious, Power, Sleep, AudioVolumeDown,
            AudioVolumeMute, AudioVolumeUp, WakeUp, Meta, Hyper, Turbo, Abort, Resume, Suspend,
            Again, Copy, Cut, Find, Open, Paste, Props, Select, Undo, Hiragana, Katakana, F1, F2,
            F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21,
            F22, F23, F24, F25, F26, F27, F28, F29, F30, F31, F32, F33, F34, F35,
        }
    };
}

/// Invokes `$callback!` with every [`NamedKey`](crate::NamedKey) variant name.
#[doc(hidden)]
#[macro_export]
macro_rules! __for_each_named_key {
    ($callback:path) => {
        $callback! {
            Alt, AltGraph, CapsLock, Control, Fn, FnLock, NumLock, ScrollLock, Shift, Symbol,
            SymbolLock, Meta, Hyper, Super, Enter, Tab, Space, ArrowDown, ArrowLeft, ArrowRight,
            ArrowUp, End, Home, PageDown, PageUp, Backspace, Clear, Copy, CrSel, Cut, Delete,
            EraseEof, ExSel, Insert, Paste, Redo, Undo, Accept, Again, Attn, Cancel, ContextMenu,
            Escape, Execute, Find, Help, Pause, Play, Props, Select, ZoomIn, ZoomOut,
            BrightnessDown, BrightnessUp, Eject, LogOff, Power, PowerOff, PrintScreen, Hibernate,
            Standby, WakeUp, AllCandidates, Alphanumeric, CodeInput, Compose, Convert, FinalMode,
            GroupFirst, GroupLast, GroupNext, GroupPrevious, ModeChange, NextCandidate, NonConvert,
            PreviousCandidate, Process, SingleCandidate, HangulMode, HanjaMode, JunjaMode, Eisu,
            Hankaku, Hiragana, HiraganaKatakana, KanaMode, KanjiMode, Katakana, Romaji, Zenkaku,
            ZenkakuHankaku, Soft1, Soft2, Soft3, Soft4, ChannelDown, ChannelUp, Close, MailForward,
            MailReply, MailSend, MediaClose, MediaFastForward, MediaPause, MediaPlay,
            MediaPlayPause, MediaRecord, MediaRewind, MediaStop, MediaTrackNext,
            MediaTrackPrevious, New, Open, Print, Save, SpellCheck, Key11, Key12, AudioBalanceLeft,
            AudioBalanceRight, AudioBassBoostDown, AudioBassBoostToggle, AudioBassBoostUp,
            AudioFaderFront, AudioFaderRear, AudioSurroundModeNext, AudioTrebleDown, AudioTrebleUp,
            AudioVolumeDown, AudioVolumeUp, AudioVolumeMute, MicrophoneToggle,
            MicrophoneVolumeDown, MicrophoneVolumeUp, MicrophoneVolumeMute, SpeechCorrectionList,
            SpeechInputToggle, LaunchApplication1, LaunchApplication2, LaunchCalendar,
            LaunchContacts, LaunchMail, LaunchMediaPlayer, LaunchMusicPlayer, LaunchPhone,
            LaunchScreenSaver, LaunchSpreadsheet, LaunchWebBrowser, LaunchWebCam,
            LaunchWordProcessor, BrowserBack, BrowserFavorites, BrowserForward, BrowserHome,
            BrowserRefresh, BrowserSearch, BrowserStop, AppSwitch, Call, Camera, CameraFocus,
            EndCall, GoBack, GoHome, HeadsetHook, LastNumberRedial, Notification, MannerMode,
            VoiceDial, TV, TV3DMode, TVAntennaCable, TVAudioDescription, TVAudioDescriptionMixDown,
            TVAudioDescriptionMixUp, TVContentsMenu, TVDataService, TVInput, TVInputComponent1,
            TVInputComponent2, TVInputComposite1, TVInputComposite2, TVInputHDMI1, TVInputHDMI2,
            TVInputHDMI3, TVInputHDMI4, TVInputVGA1, TVMediaContext, TVNetwork, TVNumberEntry,
            TVPower, TVRadioService, TVSatellite, TVSatelliteBS, TVSatelliteCS, TVSatelliteToggle,
            TVTerrestrialAnalog, TVTerrestrialDigital, TVTimer, AVRInput, AVRPower, ColorF0Red,
            ColorF1Green, ColorF2Yellow, ColorF3Blue, ColorF4Grey, ColorF5Brown,
            ClosedCaptionToggle, Dimmer, DisplaySwap, DVR, Exit, FavoriteClear0, FavoriteClear1,
            FavoriteClear2, FavoriteClear3, FavoriteRecall0, FavoriteRecall1, FavoriteRecall2,
            FavoriteRecall3, FavoriteStore0, FavoriteStore1, FavoriteStore2, FavoriteStore3, Guide,
            GuideNextDay, GuidePreviousDay, Info, InstantReplay, Link, ListProgram, LiveContent,
            Lock, MediaApps, MediaAudioTrack, MediaLast, MediaSkipBackward, MediaSkipForward,
            MediaStepBackward, MediaStepForward, MediaTopMenu, NavigateIn, NavigateNext,
            NavigateOut, NavigatePrevious, NextFavoriteChannel, NextUserProfile, OnDemand, Pairing,
            PinPDown, PinPMove, PinPToggle, PinPUp, PlaySpeedDown, PlaySpeedReset, PlaySpeedUp,
            RandomToggle, RcLowBattery, RecordSpeedNext, RfBypass, ScanChannelsToggle,
            ScreenModeNext, Settings, SplitScreenToggle, STBInput, STBPower, Subtitle, Teletext,
            VideoModeNext, Wink, ZoomToggle, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
            F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, F25, F26, F27, F28, F29,
            F30, F31, F32, F33, F34, F35,
        }
    };
}

macro_rules! define_key_codes {
    ($($name:ident),* $(,)?) => {
        /// A physical key: the position on the keyboard, independent of the layout (the W3C UI
        /// Events `code` names; `KeyW` is the key right of `KeyQ` on any layout). Game controls
        /// bind to these.
        ///
        /// ```
        /// use pragma_platform_core::KeyCode;
        ///
        /// assert_eq!(KeyCode::KeyW.name(), "KeyW");
        /// assert_eq!(KeyCode::from_name("ArrowUp"), Some(KeyCode::ArrowUp));
        /// assert_eq!(KeyCode::from_name("NoSuchKey"), None);
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum KeyCode {
            $(
                #[doc = concat!("The `", stringify!($name), "` key (W3C UI Events code).")]
                $name,
            )*
        }

        impl KeyCode {
            /// Every key code, in declaration order.
            pub const ALL: &'static [KeyCode] = &[$(KeyCode::$name),*];

            /// The W3C UI Events name of the key.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(KeyCode::$name => stringify!($name),)*
                }
            }

            /// The key code with the W3C UI Events `name`.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(KeyCode::$name),)*
                    _ => None,
                }
            }
        }
    };
}

crate::__for_each_key_code!(define_key_codes);

macro_rules! define_named_keys {
    ($($name:ident),* $(,)?) => {
        /// A logical key that produces no character: the W3C UI Events `key` names (`Enter`,
        /// `ArrowLeft`, `Shift`, `F5`). The layout decides which physical key produces it.
        ///
        /// ```
        /// use pragma_platform_core::NamedKey;
        ///
        /// assert_eq!(NamedKey::Escape.name(), "Escape");
        /// assert_eq!(NamedKey::from_name("Enter"), Some(NamedKey::Enter));
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum NamedKey {
            $(
                #[doc = concat!("The `", stringify!($name), "` key (W3C UI Events key).")]
                $name,
            )*
        }

        impl NamedKey {
            /// Every named key, in declaration order.
            pub const ALL: &'static [NamedKey] = &[$(NamedKey::$name),*];

            /// The W3C UI Events name of the key.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(NamedKey::$name => stringify!($name),)*
                }
            }

            /// The named key with the W3C UI Events `name`.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(NamedKey::$name),)*
                    _ => None,
                }
            }
        }
    };
}

crate::__for_each_named_key!(define_named_keys);

/// The OS's own code of a key the platform layer has no [`KeyCode`] for.
///
/// ```
/// use pragma_platform_core::NativeKeyCode;
///
/// let code = NativeKeyCode::Xkb(0x85);
/// assert_ne!(code, NativeKeyCode::Unidentified);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NativeKeyCode {
    /// The OS gave no code.
    Unidentified,
    /// A Windows scancode.
    Windows(u16),
    /// An XKB keycode (X11 and Wayland).
    Xkb(u32),
}

/// The physical key of a keyboard event: a known [`KeyCode`], or the OS's own code.
///
/// ```
/// use pragma_platform_core::{KeyCode, PhysicalKey};
///
/// let key = PhysicalKey::Code(KeyCode::Space);
/// assert_eq!(key.code(), Some(KeyCode::Space));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PhysicalKey {
    /// A key with a W3C code.
    Code(KeyCode),
    /// A key the platform layer has no code for.
    Unidentified(NativeKeyCode),
}

impl PhysicalKey {
    /// The key code, when the key is known.
    #[must_use]
    pub const fn code(self) -> Option<KeyCode> {
        match self {
            Self::Code(code) => Some(code),
            Self::Unidentified(_) => None,
        }
    }
}

/// The logical key of a keyboard event: what the key means under the current layout and
/// modifiers. Text fields and shortcuts read it; game controls read the [`PhysicalKey`].
///
/// ```
/// use pragma_platform_core::{LogicalKey, NamedKey};
///
/// let key = LogicalKey::Character("q".into());
/// assert_eq!(key.as_character(), Some("q"));
/// assert_eq!(LogicalKey::Named(NamedKey::Tab).as_character(), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogicalKey {
    /// A key without a character.
    Named(NamedKey),
    /// The characters the key produces under the layout (before modifiers like Ctrl apply).
    Character(String),
    /// A dead key (an accent waiting for the next key), with its character when known.
    Dead(Option<char>),
    /// A key the platform could not interpret.
    Unidentified,
}

impl LogicalKey {
    /// The characters of a [`LogicalKey::Character`] key.
    #[must_use]
    pub fn as_character(&self) -> Option<&str> {
        match self {
            Self::Character(text) => Some(text),
            _ => None,
        }
    }
}

/// Whether a key or a button went down or up.
///
/// ```
/// use pragma_platform_core::ButtonState;
///
/// assert!(ButtonState::Pressed.is_pressed());
/// assert!(!ButtonState::Released.is_pressed());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonState {
    /// Went down.
    Pressed,
    /// Went up.
    Released,
}

impl ButtonState {
    /// Whether the state is [`ButtonState::Pressed`].
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        matches!(self, Self::Pressed)
    }
}

/// The modifier keys held: Shift, Control, Alt and Super (the Windows / Logo key), as a small
/// bit set.
///
/// ```
/// use pragma_platform_core::Modifiers;
///
/// let mods = Modifiers::SHIFT | Modifiers::CONTROL;
/// assert!(mods.shift() && mods.control());
/// assert!(!mods.alt() && !mods.super_key());
/// assert!(mods.contains(Modifiers::SHIFT));
/// assert!(Modifiers::NONE.is_empty());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Modifiers(u8);

impl Modifiers {
    /// No modifiers.
    pub const NONE: Self = Self(0);
    /// Shift.
    pub const SHIFT: Self = Self(1);
    /// Control.
    pub const CONTROL: Self = Self(1 << 1);
    /// Alt (Option).
    pub const ALT: Self = Self(1 << 2);
    /// Super (the Windows key, the Logo key).
    pub const SUPER: Self = Self(1 << 3);

    /// The modifiers from the four flags.
    #[must_use]
    pub const fn from_flags(shift: bool, control: bool, alt: bool, super_key: bool) -> Self {
        let mut bits = 0;
        if shift {
            bits |= Self::SHIFT.0;
        }
        if control {
            bits |= Self::CONTROL.0;
        }
        if alt {
            bits |= Self::ALT.0;
        }
        if super_key {
            bits |= Self::SUPER.0;
        }
        Self(bits)
    }

    /// Whether every modifier of `other` is held.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether no modifier is held.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Shift is held.
    #[must_use]
    pub const fn shift(self) -> bool {
        self.contains(Self::SHIFT)
    }

    /// Control is held.
    #[must_use]
    pub const fn control(self) -> bool {
        self.contains(Self::CONTROL)
    }

    /// Alt is held.
    #[must_use]
    pub const fn alt(self) -> bool {
        self.contains(Self::ALT)
    }

    /// Super is held.
    #[must_use]
    pub const fn super_key(self) -> bool {
        self.contains(Self::SUPER)
    }
}

impl std::ops::BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// A key going down or up, as the OS reported it.
///
/// ```
/// use pragma_platform_core::{ButtonState, KeyCode, KeyEvent, LogicalKey, PhysicalKey};
///
/// let event = KeyEvent::new(
///     PhysicalKey::Code(KeyCode::KeyA),
///     LogicalKey::Character("a".into()),
///     ButtonState::Pressed,
/// );
/// assert!(event.state.is_pressed() && !event.repeat);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct KeyEvent {
    /// The key's position on the keyboard.
    pub physical_key: PhysicalKey,
    /// The key's meaning under the layout.
    pub logical_key: LogicalKey,
    /// Down or up.
    pub state: ButtonState,
    /// Whether this is an auto-repeat of a held key.
    pub repeat: bool,
}

impl KeyEvent {
    /// A non-repeat key event.
    #[must_use]
    pub const fn new(
        physical_key: PhysicalKey,
        logical_key: LogicalKey,
        state: ButtonState,
    ) -> Self {
        Self {
            physical_key,
            logical_key,
            state,
            repeat: false,
        }
    }

    /// The same event, marked as an auto-repeat (or not).
    #[must_use]
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for code in KeyCode::ALL {
            assert_eq!(KeyCode::from_name(code.name()), Some(*code));
        }
        for key in NamedKey::ALL {
            assert_eq!(NamedKey::from_name(key.name()), Some(*key));
        }
        assert!(KeyCode::ALL.len() > 150 && NamedKey::ALL.len() > 250);
    }

    #[test]
    fn modifiers() {
        let all = Modifiers::from_flags(true, true, true, true);
        assert!(all.shift() && all.control() && all.alt() && all.super_key());
        assert_eq!(
            all,
            Modifiers::SHIFT | Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER
        );
        assert_eq!(
            Modifiers::from_flags(false, false, false, false),
            Modifiers::NONE
        );
        assert!(!Modifiers::ALT.contains(Modifiers::ALT | Modifiers::SHIFT));
    }
}
