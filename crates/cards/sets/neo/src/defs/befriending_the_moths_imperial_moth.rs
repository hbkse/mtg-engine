use crate::helpers::*;
use crate::ids::BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Befriending the Moths: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Target creature you control gets +1/+1 and gains flying until end of turn.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Imperial Moth: Flying
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH,
        "Befriending the Moths",
        "{3}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![TargetSpec::creature().you_control()],
            pump_and_grant(0, 1, 1, Keyword::Flying),
        )
        .with_text("I, II — Target creature you control gets +1/+1 and gains flying until end of turn."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            BEFRIENDING_THE_MOTHS_IMPERIAL_MOTH,
            "Imperial Moth",
            "",
            &["Insect"],
            2,
            4,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Flying]),
    )
}
