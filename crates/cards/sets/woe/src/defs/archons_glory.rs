use crate::ids::ARCHONS_GLORY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Archon's Glory: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Target creature gets +2/+2 until end of turn. If this spell was bargained, that creature also gains flying and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCHONS_GLORY, "Archon's Glory", "{W}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::when(
                    Condition::bargained(),
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                    ]),
                ),
            ]),
        )
}
