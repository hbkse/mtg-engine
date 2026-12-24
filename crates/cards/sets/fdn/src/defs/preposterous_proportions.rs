use crate::helpers::*;
use crate::ids::PREPOSTEROUS_PROPORTIONS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Preposterous Proportions: Creatures you control get +10/+10 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PREPOSTEROUS_PROPORTIONS,
        "Preposterous Proportions",
        "{5}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(10),
                toughness: Amount::Fixed(10),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
        ]),
    )
}
