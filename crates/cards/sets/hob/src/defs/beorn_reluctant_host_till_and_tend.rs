use crate::ids::BEORN_RELUCTANT_HOST_TILL_AND_TEND;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beorn, Reluctant Host: Trample
// // Till and Tend: You may play an additional land this turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEORN_RELUCTANT_HOST_TILL_AND_TEND,
        "Beorn, Reluctant Host",
        "{4}{G}",
        &["Human", "Bear", "Shapeshifter"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_adventure(
        CardDefinition::sorcery(
            BEORN_RELUCTANT_HOST_TILL_AND_TEND,
            "Till and Tend",
            "{1}{G}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        ),
    )
}
