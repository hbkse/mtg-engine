//! Modular (rule 702.43): a keyword representing two abilities (702.43a):
//! "Modular N" means "This permanent enters with N +1/+1 counters on it"
//! and "When this permanent is put into a graveyard from the battlefield,
//! you may put a +1/+1 counter on target artifact creature for each +1/+1
//! counter on this permanent." 702.43b: each instance works separately.
//! "Modular—Sunburst" (702.44c): N is the number of colors of mana spent to
//! cast it, whatever its card types.
//!
//! It's built from existing pieces: `StaticAbility::EntersWithCounters`
//! (614.1c) and a dies trigger counting the counters it had as it last
//! existed (608.2h). `Ability::modular(n)` gives the abilities (to grant),
//! `CardDefinition::modular(n)` and `modular_sunburst()` print them, and "a
//! creature with modular" is `KeywordAbility::Modular`.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, Effect, Objects, Quantity};
use crate::object::CounterKind;
use crate::target::{ObjectFilter, Predicate, TargetSpec};

fn enters_with(count: Amount) -> Ability {
    Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count,
        condition: None,
    })
}

/// Rule 702.43a: modular's triggered ability, without its text.
fn dies_trigger() -> Ability {
    Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::object(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        )],
        Effect::Optional {
            effect: Box::new(Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            }),
        },
    )
}

/// `KeywordAbility::Modular`: whether the ability is modular's triggered
/// ability, whatever its N.
pub(crate) fn is_modular(ability: &Ability) -> bool {
    let (Ability::Triggered(a), Ability::Triggered(modular)) = (ability, dies_trigger()) else {
        return false;
    };
    a.trigger == modular.trigger && a.targets == modular.targets && a.effect == modular.effect
}

/// Whether `entry` is a modular triggered ability on the stack, or a copy
/// of one.
pub(crate) fn is_modular_trigger(entry: &crate::stack::StackEntry) -> bool {
    let Ability::Triggered(modular) = dies_trigger() else {
        return false;
    };
    entry.triggered
        && entry.target_specs == modular.targets
        && matches!(&entry.source, crate::stack::StackSource::Ability { effect, .. }
            if **effect == modular.effect)
}

impl Ability {
    /// "Modular N" (rule 702.43a): the keyword's abilities.
    pub fn modular(n: u32) -> Vec<Ability> {
        let counters = if n == 1 {
            "a +1/+1 counter".to_string()
        } else {
            format!("{} +1/+1 counters", super::number_word(n as i32))
        };
        vec![
            enters_with(Amount::Fixed(n as i32)),
            dies_trigger().with_text(&format!(
                "Modular {n} (This creature enters with {counters} on it. When it dies, you may put its +1/+1 counters on target artifact creature.)"
            )),
        ]
    }
}

impl CardDefinition {
    /// "Modular N" (rule 702.43), printed on this card.
    pub fn modular(self, n: u32) -> Self {
        Ability::modular(n)
            .into_iter()
            .fold(self, |c, a| c.with_ability(a))
    }

    /// "Modular—Sunburst" (rules 702.43a, 702.44c), printed on this card.
    pub fn modular_sunburst(self) -> Self {
        self.with_ability(enters_with(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ColorsOfManaSpentToCast,
        }))
        .with_ability(dies_trigger().with_text(
            "Modular—Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. When it dies, you may put its +1/+1 counters on target artifact creature.)",
        ))
    }
}
