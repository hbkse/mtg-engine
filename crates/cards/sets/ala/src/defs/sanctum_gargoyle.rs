use crate::ids::SANCTUM_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sanctum Gargoyle: Flying
// When this creature enters, you may return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_GARGOYLE,
        "Sanctum Gargoyle",
        "{3}{W}",
        &["Gargoyle"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target artifact card from your graveyard to your hand."),
    )
}
