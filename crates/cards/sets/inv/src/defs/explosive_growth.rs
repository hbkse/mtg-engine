use crate::ids::EXPLOSIVE_GROWTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Explosive Growth: Kicker {5}
// Target creature gets +2/+2 until end of turn. If this spell was kicked, that creature gets +5/+5 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPLOSIVE_GROWTH, "Explosive Growth", "{G}")
        .with_ability(Ability::kicker("{5}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::pump(0, 5, 5),
                Effect::pump(0, 2, 2),
            ),
        )
}
