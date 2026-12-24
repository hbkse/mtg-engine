use crate::ids::FEND_OFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::TargetSpec;

// Fend Off: Prevent all combat damage that would be dealt by target creature this turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEND_OFF, "Fend Off", "{1}{W}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::creature()],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
}
