use crate::helpers::*;
use crate::ids::KAPSHO_KITEFINS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kapsho Kitefins: Flying
// Whenever this creature or another creature you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAPSHO_KITEFINS,
        "Kapsho Kitefins",
        "{4}{U}{U}",
        &["Fish"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature or another creature you control enters, tap target creature an opponent controls."),
    )
}
