use crate::helpers::*;
use crate::ids::KAMI_OF_FIRES_ROAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kami of Fire's Roar: Whenever you cast a Spirit or Arcane spell, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_FIRES_ROAR,
        "Kami of Fire's Roar",
        "{3}{R}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_spirit_or_arcane(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text(
            "Whenever you cast a Spirit or Arcane spell, target creature can't block this turn.",
        ),
    )
}
