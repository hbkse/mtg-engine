use crate::helpers::*;
use crate::ids::GRAVE_EXCHANGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Exchange: Return target creature card from your graveyard to your hand. Target player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAVE_EXCHANGE, "Grave Exchange", "{4}{B}{B}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()),
            TargetSpec::player(),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(1),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
