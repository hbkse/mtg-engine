use crate::helpers::*;
use crate::ids::SELESNYA_SENTRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Selesnya Sentry: {5}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELESNYA_SENTRY,
        "Selesnya Sentry",
        "{2}{W}",
        &["Elephant", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{5}{G}: Regenerate this creature."),
    )
}
