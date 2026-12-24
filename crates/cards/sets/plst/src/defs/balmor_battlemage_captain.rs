use crate::helpers::*;
use crate::ids::BALMOR_BATTLEMAGE_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Balmor, Battlemage Captain: Flying. Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALMOR_BATTLEMAGE_CAPTAIN,
        "Balmor, Battlemage Captain",
        "{U}{R}",
        &["Bird", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::you_cast(instant_or_sorcery_spell()),
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        ]),
    ).with_text("Whenever you cast an instant or sorcery spell, creatures you control get +1/+0 and gain trample until end of turn."))
}
