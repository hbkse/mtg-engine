use crate::ids::MIGHT_OF_MURASA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Might of Murasa: Kicker {2}{G}
// Target creature gets +3/+3 until end of turn. If this spell was kicked, that creature gets +5/+5 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_OF_MURASA, "Might of Murasa", "{1}{G}")
        .with_ability(Ability::kicker("{2}{G}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::pump(0, 5, 5),
                Effect::pump(0, 3, 3),
            ),
        )
}
