use crate::ids::GIFT_OF_GROWTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gift of Growth: Kicker {2} (You may pay an additional {2} as you cast this spell.)
// Untap target creature. It gets +2/+2 until end of turn. If this spell was kicked, that creature gets +4/+4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIFT_OF_GROWTH, "Gift of Growth", "{1}{G}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::if_else(
                    Condition::Kicked,
                    Effect::pump(0, 4, 4),
                    Effect::pump(0, 2, 2),
                ),
            ]),
        )
}
