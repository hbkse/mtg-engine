use crate::helpers::*;
use crate::ids::SAFEGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::TargetSpec;

// Safeguard: {2}{W}: Prevent all combat damage that would be dealt by target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SAFEGUARD, "Safeguard", "{3}{W}{W}").with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text(
            "{2}{W}: Prevent all combat damage that would be dealt by target creature this turn.",
        ),
    )
}
