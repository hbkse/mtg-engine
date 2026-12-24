use crate::ids::ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Era of Enlightenment: (As this Saga enters and after your draw step, add a lore counter.)
// I — Scry 2.
// II — You gain 2 life.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Hand of Enlightenment: First strike
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT,
        "Era of Enlightenment",
        "{1}{W}",
    )
    .with_ability(Ability::chapter(&[1], vec![], Effect::scry(2)).with_text("I — Scry 2."))
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
        .with_text("II — You gain 2 life."),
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
            ERA_OF_ENLIGHTENMENT_HAND_OF_ENLIGHTENMENT,
            "Hand of Enlightenment",
            "",
            &["Human", "Monk"],
            2,
            2,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::FirstStrike]),
    )
}
