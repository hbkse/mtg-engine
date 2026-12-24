use crate::helpers::*;
use crate::ids::HANNA_SHIPS_NAVIGATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hanna, Ship's Navigator: {1}{W}{U}, {T}: Return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANNA_SHIPS_NAVIGATOR,
        "Hanna, Ship's Navigator",
        "{1}{W}{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{W}{U}, {T}: Return target artifact or enchantment card from your graveyard to your hand."),
    )
}
