use crate::ids::COLOSSAL_GROWTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Colossal Growth: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Target creature gets +3/+3 until end of turn. If this spell was kicked, instead that creature gets +4/+4 and gains trample and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLOSSAL_GROWTH, "Colossal Growth", "{1}{G}")
        .with_ability(Ability::kicker("{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::seq(vec![
                    Effect::pump(0, 4, 4),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
                Effect::pump(0, 3, 3),
            ),
        )
}
