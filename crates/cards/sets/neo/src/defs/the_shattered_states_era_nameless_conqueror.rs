use crate::ids::THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

use crate::helpers::*;

// The Shattered States Era: (As this Saga enters and after your draw step, add a lore counter.)
// I — Gain control of target creature until end of turn. Untap it. It gains haste until end of turn.
// II — Creatures you control get +1/+0 until end of turn.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Nameless Conqueror: Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR,
        "The Shattered States Era",
        "{4}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_text("I — Gain control of target creature until end of turn. Untap it. It gains haste until end of turn."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], pump_all(creatures_you_control(), Amount::Fixed(1)))
            .with_text("II — Creatures you control get +1/+0 until end of turn."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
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
            THE_SHATTERED_STATES_ERA_NAMELESS_CONQUEROR,
            "Nameless Conqueror",
            "",
            &["Human", "Samurai"],
            3,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Trample, Haste]),
    )
}
