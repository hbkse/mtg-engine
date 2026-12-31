use crate::helpers::*;
use crate::ids::ADELIZ_THE_CINDER_WIND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Adeliz, the Cinder Wind: Flying, haste
// Whenever you cast an instant or sorcery spell, Wizards you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADELIZ_THE_CINDER_WIND,
        "Adeliz, the Cinder Wind",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            // Only the Wizards there as it resolves (611.2c).
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Wizard").you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, Wizards you control get +1/+1 until end of turn."),
    )
}
