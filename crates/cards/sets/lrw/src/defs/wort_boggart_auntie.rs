use crate::ids::WORT_BOGGART_AUNTIE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wort, Boggart Auntie: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// At the beginning of your upkeep, you may return target Goblin card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORT_BOGGART_AUNTIE,
        "Wort, Boggart Auntie",
        "{2}{B}{R}",
        &["Goblin", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Goblin"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("At the beginning of your upkeep, you may return target Goblin card from your graveyard to your hand."),
    )
}
