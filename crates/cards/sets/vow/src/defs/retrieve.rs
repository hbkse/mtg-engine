use crate::helpers::*;
use crate::ids::RETRIEVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Retrieve: Return up to one target creature card and up to one target noncreature permanent card from your graveyard to your hand. Exile Retrieve.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETRIEVE, "Retrieve", "{2}{G}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
            TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .not_type(CardType::Creature),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
