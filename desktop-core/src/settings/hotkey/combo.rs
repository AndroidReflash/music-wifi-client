use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use crate::settings::{HotkeyAction, HotkeyBinding, PhysicalKeyId};

/// Пауза перед первым повтором удержанного сочетания (действия с [HotkeyAction::repeats]).
pub const REPEAT_DELAY: Duration = Duration::from_millis(500);
/// Интервал между повторами удержанного сочетания.
pub const REPEAT_INTERVAL: Duration = Duration::from_millis(250);

/// Общий трекер нажатий для оконных и глобальных клавиш.
///
/// Хранит множество зажатых клавиш (включая клавиши-модификаторы как обычные клавиши).
/// Действие срабатывает, когда множество зажатых клавиш **точно совпадает** с назначенным
/// сочетанием (1..=3 клавиш, порядок не важен, лишних зажатых клавиш быть не должно).
/// Повторные события нажатия уже зажатой клавиши (автоповтор клавиатуры) не считаются новыми;
/// для действий с [HotkeyAction::repeats] повторы удержания эмулируются самим трекером.
#[derive(Debug, Default)]
pub struct ComboTracker {
    pressed: BTreeSet<PhysicalKeyId>,
    repeating: Option<Repeating>,
}

#[derive(Debug, Clone, Copy)]
struct Repeating {
    action: HotkeyAction,
    next_at: Instant,
}

impl ComboTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pressed(&self) -> &BTreeSet<PhysicalKeyId> {
        &self.pressed
    }

    /// Нажатие клавиши. `repeat` — автоповтор платформы (клавиша не была отпущена); игнорируется.
    /// Возвращает действия, которые нужно выполнить.
    pub fn key_down(
        &mut self,
        key: PhysicalKeyId,
        repeat: bool,
        bindings: &BTreeMap<HotkeyAction, HotkeyBinding>,
        now: Instant,
    ) -> Vec<HotkeyAction> {
        if repeat || !self.pressed.insert(key) {
            return Vec::new();
        }

        self.refresh(bindings, now)
    }

    /// Отпускание клавиши.
    pub fn key_up(&mut self, key: PhysicalKeyId, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>) {
        self.pressed.remove(&key);
        self.refresh_repeating(bindings);
    }

    /// Таймер повторов удерживаемых действий. Вызывать регулярно.
    pub fn tick(&mut self, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>, now: Instant) -> Vec<HotkeyAction> {
        self.refresh_repeating(bindings);

        let Some(repeating) = self.repeating else {
            return Vec::new();
        };

        if now < repeating.next_at {
            return Vec::new();
        }

        let mut fired = Vec::new();
        let mut next_at = repeating.next_at;

        while next_at <= now {
            fired.push(repeating.action);
            next_at += REPEAT_INTERVAL;
        }

        if let Some(state) = self.repeating.as_mut() {
            state.next_at = next_at;
        }

        fired
    }

    pub fn is_repeating(&self) -> bool {
        self.repeating.is_some()
    }

    pub fn next_repeat_at(&self) -> Option<Instant> {
        self.repeating.map(|repeating| repeating.next_at)
    }

    /// Сброс (потеря фокуса, закрытие диалога, окончание глобального захвата).
    pub fn clear(&mut self) {
        self.pressed.clear();
        self.repeating = None;
    }

    /// После изменения набора зажатых клавиш или назначений: срабатывание + состояние повтора.
    fn refresh(&mut self, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>, now: Instant) -> Vec<HotkeyAction> {
        let Some(action) = self.matched(bindings) else {
            self.repeating = None;
            return Vec::new();
        };

        if action.repeats() {
            self.repeating = Some(Repeating {
                action,
                next_at: now + REPEAT_DELAY,
            });
        } else {
            self.repeating = None;
        }

        vec![action]
    }

    /// Повтор продолжается, только пока сочетание точно зажато и действие то же.
    fn refresh_repeating(&mut self, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>) {
        if let Some(repeating) = self.repeating {
            if self.matched(bindings) != Some(repeating.action) || !repeating.action.repeats() {
                self.repeating = None;
            }
        }
    }

    fn matched(&self, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>) -> Option<HotkeyAction> {
        bindings
            .iter()
            .find(|(_, bound)| bound.keys() == &self.pressed)
            .map(|(action, _)| *action)
    }
}
