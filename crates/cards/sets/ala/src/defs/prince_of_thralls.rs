use crate::helpers::*;
use crate::ids::PRINCE_OF_THRALLS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prince of Thralls: Whenever a permanent an opponent controls is put into a graveyard, put that card onto the battlefield under your control unless that opponent pays 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRINCE_OF_THRALLS,
        "Prince of Thralls",
        "{4}{U}{B}{B}{R}",
        &["Demon"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().opponent_controls(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 3,
                },
                then: None,
                otherwise: Some(Box::new(Effect::put_onto_battlefield(Objects::Triggering))),
            },
        )
        .with_text("Whenever a permanent an opponent controls is put into a graveyard, put that card onto the battlefield under your control unless that opponent pays 3 life."),
    )
}
