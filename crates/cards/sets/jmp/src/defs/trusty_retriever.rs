use crate::helpers::*;
use crate::ids::TRUSTY_RETRIEVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trusty Retriever: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRUSTY_RETRIEVER, "Trusty Retriever", "{3}{W}", &["Dog"], 2, 3).with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one(Objects::This, 1)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .any_type(&[CardType::Artifact, CardType::Enchantment])
                            .you_own(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Return target artifact or enchantment card from your graveyard to your hand."),
    )
}
