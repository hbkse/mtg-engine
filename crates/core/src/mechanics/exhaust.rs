//! Exhaust (rule 702.177): an activated ability that can be activated only
//! once (`ActivatedAbility::once_ever`), marked `ActivatedAbility::exhaust`
//! so effects can refer to it (702.177a):
//! - "whenever you activate an exhaust ability" is
//!   `Trigger::activates_exhaust` over `GameEvent::AbilityActivated`
//!   (`EventPredicate::ExhaustAbility`), which an exhaust mana ability's
//!   activation fires too (`EventPredicate::IncludingManaAbilities`);
//! - "exhaust abilities of [permanents] cost {N} less" is
//!   `StaticAbility::KeywordAbilitiesCostLess` with
//!   `ActivatedKeyword::Exhaust` (`casting::reduce_activation_cost`);
//! - "you may activate exhaust abilities as though they haven't been
//!   activated" is `StaticAbility::ActivateAsThoughNotActivated`, through
//!   the `activations_allowed` extension point. Rule 702.177b: "as long as
//!   you haven't activated an exhaust ability this turn" means "haven't
//!   begun to": an exhaust mana ability activated while paying for an
//!   exhaust ability (or after another in the same payment) doesn't get it.

use crate::ability::{
    Ability, ActivatedAbility, ActivatedKeyword, Cost, StaticAbility, Trigger, Who,
};
use crate::effect::{Condition, Effect};
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::ids::PlayerId;
use crate::state::GameState;
use crate::target::TargetSpec;

impl Ability {
    /// Exhaust (rule 702.177a): "Exhaust — [Cost]: [Effect]" means
    /// "[Cost]: [Effect]. Activate only once." `sorcery_speed` for
    /// "Activate only as a sorcery."
    pub fn exhaust(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
        sorcery_speed: bool,
    ) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            exhaust: true,
            sorcery_speed,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }

    /// An exhaust mana ability (rules 702.177a, 605.1a): "Exhaust — {G},
    /// {T}: Add three mana of any one color." It resolves at once, without
    /// the stack, and can be activated only once.
    pub fn exhaust_mana(costs: Vec<Cost>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_ever: true,
            exhaust: true,
            mana_ability: true,
            ..ActivatedAbility::new(costs, vec![], effect)
        })
    }
}

impl EventFilter {
    /// "[Who] activate(s) an exhaust ability" (rule 702.177a), mana
    /// abilities included unless `mana_abilities` is false ("an exhaust
    /// ability that isn't a mana ability").
    pub fn exhaust_activated(who: Who, mana_abilities: bool) -> EventFilter {
        let f = EventFilter::new(EventKind::AbilityActivated)
            .by(who)
            .with(EventPredicate::KeywordAbility(ActivatedKeyword::Exhaust));
        if mana_abilities {
            f.with(EventPredicate::IncludingManaAbilities)
        } else {
            f
        }
    }
}

impl Trigger {
    /// "Whenever [who] activate(s) an exhaust ability" (rules 702.177a,
    /// 602.2b): mana abilities included. The player is
    /// `PlayerRef::Triggering`.
    pub fn activates_exhaust(who: Who) -> Trigger {
        Trigger::On(EventFilter::exhaust_activated(who, true))
    }
}

impl Condition {
    /// "You haven't activated an exhaust ability this turn" (rule
    /// 702.177b; the ability being activated is judged by
    /// `mechanics::exhaust`, "begun to activate").
    pub fn no_exhaust_activated_this_turn() -> Condition {
        Condition::Not(Box::new(Condition::Happened {
            event: EventFilter::exhaust_activated(Who::You, true),
            window: Window::ThisTurn,
        }))
    }
}

impl StaticAbility {
    /// "During your turn, as long as you haven't activated an exhaust
    /// ability this turn, you may activate exhaust abilities as though they
    /// haven't been activated" (rules 702.177a-b).
    pub fn exhaust_as_though_not_activated() -> StaticAbility {
        StaticAbility::Conditional {
            condition: Condition::All(vec![
                Condition::YourTurn,
                Condition::no_exhaust_activated_this_turn(),
            ]),
            ability: Box::new(StaticAbility::ActivateAsThoughNotActivated {
                keyword: ActivatedKeyword::Exhaust,
            }),
        }
    }
}

/// Whether `player` may activate `form` as though it hadn't been activated
/// (`StaticAbility::ActivateAsThoughNotActivated`). Rule 702.177b: not an
/// exhaust ability's once `exhaust_begun`.
pub(crate) fn as_though_not_activated(
    s: &GameState,
    form: &ActivatedAbility,
    keyword_ability: Option<&Ability>,
    player: PlayerId,
    exhaust_begun: bool,
) -> bool {
    if form.exhaust && exhaust_begun {
        return false;
    }
    s.player_statics(player).iter().any(|st| {
        matches!(st, StaticAbility::ActivateAsThoughNotActivated { keyword } if keyword.marks(keyword_ability, form))
    })
}
