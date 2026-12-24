use crate::helpers::*;
use crate::ids::CHARMING_SCOUNDREL;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Charming Scoundrel: Haste
// When this creature enters, choose one —
// • Discard a card, then draw a card.
// • Create a Treasure token.
// • Create a Wicked Role token attached to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARMING_SCOUNDREL,
        "Charming Scoundrel",
        "{1}{R}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::seq(vec![discard(1), Effect::draw(1)])),
                (
                    vec![],
                    Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
                ),
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    create_role(token_ids::WICKED, Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Discard a card, then draw a card.\n• Create a Treasure token.\n• Create a Wicked Role token attached to target creature you control."),
    )
}
