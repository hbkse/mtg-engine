use crate::ids::PULL_FROM_THE_GRAVE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pull from the Grave: Return up to two target creature cards from your graveyard to your hand. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PULL_FROM_THE_GRAVE, "Pull from the Grave", "{2}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Creature)
                    .you_control(),
            )
            .optional(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Creature)
                    .you_control(),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::gain_life(2),
        ]),
    )
}
