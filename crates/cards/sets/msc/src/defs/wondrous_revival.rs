use crate::helpers::*;
use crate::ids::WONDROUS_REVIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wondrous Revival: Return up to three target Hero creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WONDROUS_REVIVAL, "Wondrous Revival", "{4}{W}{W}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard().subtype("Hero"))
                .up_to(Amount::Fixed(3)),
        ],
        Effect::put_onto_battlefield(Objects::EachTarget),
    )
}
