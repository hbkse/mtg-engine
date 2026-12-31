use crate::ids::PILLAR_OF_FLAME;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pillar of Flame: Pillar of Flame deals 2 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PILLAR_OF_FLAME, "Pillar of Flame", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(2, 0).named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
        ]),
    )
}
