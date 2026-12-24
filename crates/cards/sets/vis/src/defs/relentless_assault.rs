use crate::ids::RELENTLESS_ASSAULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Relentless Assault: Untap all creatures that attacked this turn. After this main phase, there is an additional combat phase followed by an additional main phase.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RELENTLESS_ASSAULT, "Relentless Assault", "{2}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(
                ObjectFilter::creature().attacked_this_turn(),
            )),
            // Rule 500.8.
            Effect::additional_combat_and_main_phase(),
        ]),
    )
}
