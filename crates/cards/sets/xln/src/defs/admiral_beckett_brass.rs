use crate::helpers::*;
use crate::ids::ADMIRAL_BECKETT_BRASS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Admiral Beckett Brass: Other Pirates you control get +1/+1.
// At the beginning of your end step, gain control of target nonland permanent controlled by a player who was dealt combat damage by three or more Pirates this turn.
pub fn card() -> CardDefinition {
    // Rules 608.2h / 700.1: counted for each permanent's controller, the
    // Pirates judged as they dealt the damage.
    let three_pirates = Amount::CountDistinct {
        event: EventFilter::player_dealt_damage(Who::Any, Some(true))
            .source(ObjectFilter::permanent().subtype("Pirate"))
            .with(EventPredicate::PlayerIs(PlayerRef::ItsController)),
        window: Window::ThisTurn,
        role: EventRole::Source,
    };
    CardDefinition::creature(
        ADMIRAL_BECKETT_BRASS,
        "Admiral Beckett Brass",
        "{1}{U}{B}{R}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Pirate")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                nonland_permanent().amount_for_it_at_least(three_pirates, 3),
            )],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("At the beginning of your end step, gain control of target nonland permanent controlled by a player who was dealt combat damage by three or more Pirates this turn."),
    )
}
