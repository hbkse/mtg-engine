use crate::ids::SYLVAN_HIEROPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sylvan Hierophant: When this creature dies, exile it, then return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_HIEROPHANT,
        "Sylvan Hierophant",
        "{1}{G}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .other(),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                Effect::ReturnToHand(Objects::Target(0)),
            ]),
        )
        .with_text("When this creature dies, exile it, then return another target creature card from your graveyard to your hand."),
    )
}
