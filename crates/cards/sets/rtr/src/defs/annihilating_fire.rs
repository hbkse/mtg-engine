use crate::ids::ANNIHILATING_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Annihilating Fire: Annihilating Fire deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANNIHILATING_FIRE, "Annihilating Fire", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
        ]),
    )
}
