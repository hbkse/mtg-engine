use crate::helpers::*;
use crate::ids::SQUIRMING_EMERGENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Squirming Emergence: Fathomless descent — Return to the battlefield target nonland permanent card in your graveyard with mana value less than or equal to the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SQUIRMING_EMERGENCE, "Squirming Emergence", "{1}{B}{G}").spell(
        vec![TargetSpec::object(
            nonland_permanent_card_in_your_graveyard()
                .max_mana_value_amount(count(permanent_card(FilterZone::Graveyard).you_control())),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    )
}
