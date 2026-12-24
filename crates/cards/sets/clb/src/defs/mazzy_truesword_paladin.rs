use crate::helpers::*;
use crate::ids::MAZZY_TRUESWORD_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Mazzy, Truesword Paladin: Whenever an enchanted creature attacks one of your opponents, it gets +2/+0 and gains trample until end of turn.
// Whenever an Aura you control is put into your graveyard from the battlefield, exile it. Until the end of your next turn, you may cast that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAZZY_TRUESWORD_PALADIN,
        "Mazzy, Truesword Paladin",
        "{1}{R}{G}{W}",
        &["Halfling", "Knight"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .enchanted(true)
                    .attacking_player(ControllerFilter::Opponent),
            ),
            vec![],
            pump_and_grant(Objects::Triggering, 2, 0, Keyword::Trample),
        )
        .with_text("Whenever an enchanted creature attacks one of your opponents, it gets +2/+0 and gains trample until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .you_control()
                    .you_own(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever an Aura you control is put into your graveyard from the battlefield, exile it. Until the end of your next turn, you may cast that card."),
    )
}
