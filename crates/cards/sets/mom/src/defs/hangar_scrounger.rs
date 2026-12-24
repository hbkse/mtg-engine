use crate::ids::HANGAR_SCROUNGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Hangar Scrounger: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANGAR_SCROUNGER,
        "Hangar Scrounger",
        "{2}{R}",
        &["Dwarf", "Pilot"],
        2,
        1,
    )
    .with_backup(
        1,
        vec![
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text(
                "Whenever this creature becomes tapped, you may discard a card. If you do, draw a card.",
            ),
        ],
    )
}
