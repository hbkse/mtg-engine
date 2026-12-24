use crate::helpers::*;
use crate::ids::ADAGIA_WINDSWEPT_BASTION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::TargetSpec;

// Adagia, Windswept Bastion: This land enters tapped.
// {T}: Add {W}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Planet. Station only as a sorcery.)
// 12+ | {3}{W}, {T}: Create a token that's a copy of target artifact or enchantment you control, except it's legendary. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    planet(
        ADAGIA_WINDSWEPT_BASTION,
        "Adagia, Windswept Bastion",
        White,
        vec![Ability::activated_sorcery(
            vec![mana("{3}{W}"), Cost::Tap],
            vec![TargetSpec::object(artifact_or_enchantment().you_control())],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    add_supertypes: vec![Supertype::Legendary],
                    ..Default::default()
                },
                tapped: false,
},
        )
        .with_text("{3}{W}, {T}: Create a token that's a copy of target artifact or enchantment you control, except it's legendary. Activate only as a sorcery.")],
    )
}
