use crate::ids::BLINDING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Blinding Angel: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature deals combat damage to a player, that player skips their next combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLINDING_ANGEL,
        "Blinding Angel",
        "{3}{W}{W}",
        &["Angel"],
        2,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::skip_next_combat_phase(PlayerRef::Triggering),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player skips their next combat phase."),
    )
}
