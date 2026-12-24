use crate::helpers::*;
use crate::ids::GRAVESHIFTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Graveshifter: Changeling (This card is every creature type.)
// When this creature enters, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVESHIFTER,
        "Graveshifter",
        "{3}{B}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target creature card from your graveyard to your hand."),
    )
}
