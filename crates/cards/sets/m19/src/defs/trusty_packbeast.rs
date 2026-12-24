use crate::ids::TRUSTY_PACKBEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trusty Packbeast: When this creature enters, return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRUSTY_PACKBEAST, "Trusty Packbeast", "{2}{W}", &["Beast"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(Artifact)
                        .you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, return target artifact card from your graveyard to your hand."),
        )
}
