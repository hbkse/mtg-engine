use crate::ids::WORKSHOP_ASSISTANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Workshop Assistant: When this creature dies, return another target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORKSHOP_ASSISTANT, "Workshop Assistant", "{3}", &["Construct"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact)
                        .other(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature dies, return another target artifact card from your graveyard to your hand."),
        )
}
