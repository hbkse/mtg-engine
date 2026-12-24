use crate::helpers::*;
use crate::ids::DUNE_DIVINER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dune Diviner: {1}, Tap an untapped Desert you control: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNE_DIVINER,
        "Dune Diviner",
        "{2}{G}",
        &["Snake", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::tap_matching(ObjectFilter::permanent().subtype("Desert").you_control(), 1),
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}, Tap an untapped Desert you control: You gain 1 life."),
    )
}
