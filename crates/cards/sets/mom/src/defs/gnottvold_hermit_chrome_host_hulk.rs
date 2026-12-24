use crate::helpers::*;
use crate::ids::GNOTTVOLD_HERMIT_CHROME_HOST_HULK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Gnottvold Hermit: {5}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2 life.)
// // Chrome Host Hulk: Whenever this creature attacks, up to one other target creature has base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNOTTVOLD_HERMIT_CHROME_HOST_HULK,
        "Gnottvold Hermit",
        "{3}{G}",
        &["Troll"],
        4,
        4,
    )
    .with_ability(transform_ability(
        "{5}{U/P}",
        "{5}{U/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            GNOTTVOLD_HERMIT_CHROME_HOST_HULK,
            "Chrome Host Hulk",
            "",
            &["Phyrexian", "Troll"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Green, Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::creature().other().optional()],
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(5),
                    Amount::Fixed(5),
                    true,
                ),
            )
            .with_text("Whenever this creature attacks, up to one other target creature has base power and toughness 5/5 until end of turn."),
        ),
    )
}
