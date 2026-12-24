use crate::ids::FIREBIRD_BLAZING_RANGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Firebird, Blazing Ranger: Flying
// Whenever Firebird attacks, other attacking creatures get +X/+0 until end of turn, where X is Firebird's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIREBIRD_BLAZING_RANGER, "Firebird, Blazing Ranger", "{2}{R}", &["Human", "Ranger", "Hero"], 1, 3)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().attacking().other()),
            power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever Firebird attacks, other attacking creatures get +X/+0 until end of turn, where X is Firebird's power."),
    )
}
