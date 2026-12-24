use crate::helpers::*;
use crate::ids::LADY_EVANGELA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::TargetSpec;

// Lady Evangela: {W}{B}, {T}: Prevent all combat damage that would be dealt by target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_EVANGELA,
        "Lady Evangela",
        "{W}{U}{B}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text("{W}{B}, {T}: Prevent all combat damage that would be dealt by target creature this turn."),
    )
}
