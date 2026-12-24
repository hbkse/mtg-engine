use crate::ids::MALAKIR_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Malakir Familiar: Flying, deathtouch
// Whenever you gain life, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAKIR_FAMILIAR,
        "Malakir Familiar",
        "{2}{B}",
        &["Bat"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you gain life, this creature gets +1/+1 until end of turn."),
    )
}
