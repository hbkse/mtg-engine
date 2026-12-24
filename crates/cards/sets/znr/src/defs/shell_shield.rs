use crate::ids::SHELL_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shell Shield: Kicker {1}
// Target creature you control gets +0/+3 until end of turn. If this spell was kicked, that creature also gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELL_SHIELD, "Shell Shield", "{U}")
        .with_ability(Ability::kicker("{1}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 0, 3),
                Effect::when(
                    Condition::Kicked,
                    Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                ),
            ]),
        )
}
