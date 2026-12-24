use crate::ids::SILVER_RAVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Silver Raven: Flying
// When this creature enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_RAVEN, "Silver Raven", "{U}", &["Bird"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(1))
                .with_text("When this creature enters, scry 1."),
        )
}
