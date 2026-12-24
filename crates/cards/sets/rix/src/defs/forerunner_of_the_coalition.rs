use crate::ids::FORERUNNER_OF_THE_COALITION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Forerunner of the Coalition: When this creature enters, you may search your library for a Pirate card, reveal it, then shuffle and put that card on top.
// Whenever another Pirate you control enters, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORERUNNER_OF_THE_COALITION,
        "Forerunner of the Coalition",
        "{2}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Pirate"),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            },
        )
        .with_text("When this creature enters, you may search your library for a Pirate card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Pirate")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: mtg_engine_core::effect::Amount::Fixed(1),
            },
        )
        .with_text("Whenever another Pirate you control enters, each opponent loses 1 life."),
    )
}
