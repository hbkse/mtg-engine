use crate::ids::MYR_RETRIEVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Myr Retriever: When this creature dies, return another target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_RETRIEVER, "Myr Retriever", "{2}", &["Myr"], 1, 1)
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
