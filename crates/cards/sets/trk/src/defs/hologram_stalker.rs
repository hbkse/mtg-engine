use crate::helpers::*;
use crate::ids::HOLOGRAM_STALKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Hologram Stalker: When this creature enters, return target permanent card from your graveyard to your hand.
// Whenever a card leaves your graveyard, create a 3/3 colorless Illusion artifact creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLOGRAM_STALKER,
        "Hologram Stalker",
        "{4}{G}{G}",
        &["Hirogen", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::On(card_leaves_your_graveyard()),
            vec![],
            Effect::create_tokens(token("trk", token_ids::ILLUSION_3_3_COLORLESS), 1),
        )
        .with_text("Whenever a card leaves your graveyard, create a 3/3 colorless Illusion artifact creature token. This ability triggers only once each turn."),
    )
}
