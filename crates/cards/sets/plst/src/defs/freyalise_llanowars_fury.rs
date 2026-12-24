use crate::helpers::*;
use crate::ids::FREYALISE_LLANOWARS_FURY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Freyalise, Llanowar's Fury: +2: Create a 1/1 green Elf Druid creature token with "{T}: Add {G}."
// −2: Destroy target artifact or enchantment.
// −6: Draw a card for each green creature you control.
// Freyalise, Llanowar's Fury can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        FREYALISE_LLANOWARS_FURY,
        "Freyalise, Llanowar's Fury",
        "{3}{G}{G}",
        "Freyalise",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::create_tokens(token("c14", token_ids::ELF_DRUID), 1),
        )
        .with_text("+2: Create a 1/1 green Elf Druid creature token with \"{T}: Add {G}.\""),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−2: Destroy target artifact or enchantment."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control().color(Color::Green)),
            },
        )
        .with_text("−6: Draw a card for each green creature you control."),
    )
}
