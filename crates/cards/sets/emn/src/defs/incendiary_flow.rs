use crate::ids::INCENDIARY_FLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incendiary Flow: Incendiary Flow deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCENDIARY_FLOW, "Incendiary Flow", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
        ]),
    )
}
