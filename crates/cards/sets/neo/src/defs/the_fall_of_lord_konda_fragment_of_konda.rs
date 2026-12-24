use crate::ids::THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Fall of Lord Konda: (As this Saga enters and after your draw step, add a lore counter.)
// I — Exile target creature an opponent controls with mana value 4 or greater.
// II — Each player gains control of all permanents they own.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Fragment of Konda: Defender
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA,
        "The Fall of Lord Konda",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().min_mana_value(4),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("I — Exile target creature an opponent controls with mana value 4 or greater."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Matching(ObjectFilter::permanent().owned_by(ControllerFilter::ThatPlayer)),
                    player: PlayerRef::ThatPlayer,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("II — Each player gains control of all permanents they own."),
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
            THE_FALL_OF_LORD_KONDA_FRAGMENT_OF_KONDA,
            "Fragment of Konda",
            "",
            &["Human", "Noble"],
            1,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::draw(1),
            )
            .with_text("When this creature dies, draw a card."),
        ),
    )
}
