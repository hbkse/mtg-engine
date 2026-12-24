use crate::helpers::*;
use crate::ids::TATO_FARMER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, TargetSpec};

// Tato Farmer: Landfall — Whenever a land you control enters, you may get two rad counters.
// {T}: Put target land card in a graveyard that was milled this turn onto the battlefield tapped under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TATO_FARMER, "Tato Farmer", "{2}{G}", &["Zombie", "Mutant", "Peasant"], 1, 4)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::rad_counters(PlayerRef::Controller, 2)),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may get two rad counters."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Land)
                        .events_this_turn(
                            EventFilter::milled(Who::Any, ObjectFilter::in_zone(FilterZone::Any)),
                            EventRole::Object,
                        ),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("{T}: Put target land card in a graveyard that was milled this turn onto the battlefield tapped under your control."),
        )
}
