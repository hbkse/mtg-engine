use crate::ids::VANGUARD_SUPPRESSOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vanguard Suppressor: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Flying
// Suppressing Fire — Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANGUARD_SUPPRESSOR,
        "Vanguard Suppressor",
        "{3}{U}",
        &["Astartes", "Warrior"],
        3,
        2,
    )
    .squad("{2}")
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Suppressing Fire — Whenever this creature deals combat damage to a player, draw a card."),
    )
}
