use crate::helpers::*;
use crate::ids::KHENRA_SPELLSPEAR_GITAXIAN_SPELLSTALKER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Khenra Spellspear: Trample
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// {3}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
// // Gitaxian Spellstalker: Trample, ward {2}, prowess, prowess (Each instance of prowess triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHENRA_SPELLSPEAR_GITAXIAN_SPELLSTALKER,
        "Khenra Spellspear",
        "{1}{R}",
        &["Jackal", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::prowess())
    .with_ability(transform_ability(
        "{3}{U/P}",
        "{3}{U/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            KHENRA_SPELLSPEAR_GITAXIAN_SPELLSTALKER,
            "Gitaxian Spellstalker",
            "",
            &["Phyrexian", "Jackal"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Blue, Color::Red])
        .with_keywords(&[Trample])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::prowess())
        .with_ability(Ability::prowess()),
    )
}
