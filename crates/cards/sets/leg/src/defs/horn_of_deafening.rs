use crate::helpers::*;
use crate::ids::HORN_OF_DEAFENING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::TargetSpec;

// Horn of Deafening: {2}, {T}: Prevent all combat damage that would be dealt by target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORN_OF_DEAFENING, "Horn of Deafening", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text(
            "{2}, {T}: Prevent all combat damage that would be dealt by target creature this turn.",
        ),
    )
}
