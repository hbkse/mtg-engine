use crate::helpers::*;
use crate::ids::PATRON_OF_THE_AKKI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Patron of the Akki: Goblin offering
// Whenever Patron of the Akki attacks, creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATRON_OF_THE_AKKI, "Patron of the Akki", "{4}{R}{R}", &["Spirit"], 5, 5)
        .legendary()
        .with_ability(Ability::offering(ObjectFilter::permanent().subtype("Goblin")))
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            })
            .with_text("Whenever Patron of the Akki attacks, creatures you control get +2/+0 until end of turn."),
        )
}
