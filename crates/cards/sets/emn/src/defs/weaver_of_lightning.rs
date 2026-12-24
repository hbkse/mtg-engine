use crate::helpers::*;
use crate::ids::WEAVER_OF_LIGHTNING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Weaver of Lightning: Reach (This creature can block creatures with flying.)
// Whenever you cast an instant or sorcery spell, this creature deals 1 damage to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEAVER_OF_LIGHTNING,
        "Weaver of Lightning",
        "{2}{R}",
        &["Human", "Shaman"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature deals 1 damage to target creature an opponent controls."),
    )
}
