use crate::helpers::*;
use crate::ids::KOR_HAVEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kor Haven: {T}: Add {C}.
// {1}{W}, {T}: Prevent all combat damage that would be dealt by target attacking creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(KOR_HAVEN, "Kor Haven")
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
        )
        .with_text("{1}{W}, {T}: Prevent all combat damage that would be dealt by target attacking creature this turn."),
    )
}
