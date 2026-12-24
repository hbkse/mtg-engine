use crate::ids::CANDY_GRAPPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Candy Grapple: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Target creature gets -3/-3 until end of turn. If this spell was bargained, that creature gets -5/-5 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CANDY_GRAPPLE, "Candy Grapple", "{1}{B}")
        .with_ability(Ability::bargain())
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::bargained(),
                Effect::pump(0, -5, -5),
                Effect::pump(0, -3, -3),
            ),
        )
}
