use crate::helpers::*;
use crate::ids::MIRRORPOOL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// Mirrorpool: This land enters tapped.
// {T}: Add {C}.
// {2}{C}, {T}, Sacrifice this land: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
// {4}{C}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(MIRRORPOOL, "Mirrorpool")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{C}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                Effect::copy_spell(0),
            )
            .with_text("{2}{C}, {T}, Sacrifice this land: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{C}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creatures_you_control())],
                token_copy(Objects::Target(0), Default::default()),
            )
            .with_text("{4}{C}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control."),
        )
}
