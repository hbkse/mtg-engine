use crate::helpers::*;
use crate::ids::TEFERIS_VEIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Teferi's Veil: Whenever a creature you control attacks, it phases out at end of combat. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEFERIS_VEIL, "Teferi's Veil", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control()),
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::phase_out(Objects::Triggering),
            ),
        )
        .with_text("Whenever a creature you control attacks, it phases out at end of combat."),
    )
}
