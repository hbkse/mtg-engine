use crate::ids::LOST_IN_A_LABYRINTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lost in a Labyrinth: Target creature gets -3/-0 until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOST_IN_A_LABYRINTH, "Lost in a Labyrinth", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -3, 0), Effect::scry(1)]),
    )
}
