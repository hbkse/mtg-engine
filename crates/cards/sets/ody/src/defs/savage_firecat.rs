use crate::helpers::*;
use crate::ids::SAVAGE_FIRECAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Savage Firecat: Trample
// This creature enters with seven +1/+1 counters on it.
// Whenever you tap a land for mana, remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGE_FIRECAT,
        "Savage Firecat",
        "{3}{R}{R}",
        &["Elemental", "Cat"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(7)))
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you tap a land for mana, remove a +1/+1 counter from this creature."),
    )
}
