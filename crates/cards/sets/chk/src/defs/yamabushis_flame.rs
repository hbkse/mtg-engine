use crate::ids::YAMABUSHIS_FLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Yamabushi's Flame: Yamabushi's Flame deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YAMABUSHIS_FLAME, "Yamabushi's Flame", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0).named("damaged"),
            Effect::exile_instead_of_dying(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
        ]),
    )
}
