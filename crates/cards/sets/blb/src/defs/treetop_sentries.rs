use crate::ids::TREETOP_SENTRIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Treetop Sentries: Reach
// When this creature enters, you may forage. If you do, draw a card. (To forage, exile three cards from your graveyard or sacrifice a Food.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_SENTRIES,
        "Treetop Sentries",
        "{3}{G}",
        &["Squirrel", "Archer"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Forage,
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may forage. If you do, draw a card."),
    )
}
