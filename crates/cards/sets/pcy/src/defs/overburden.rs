use crate::helpers::*;
use crate::ids::OVERBURDEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Overburden: Whenever a player puts a nontoken creature onto the battlefield, that player returns a land they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OVERBURDEN, "Overburden", "{1}{U}").with_ability(
        Ability::triggered(
            // Rules 302.2, 608.2c: the player who puts it there, whoever
            // controls it.
            Trigger::On(EventFilter::puts_onto_battlefield(
                Who::Any,
                ObjectFilter::creature().token(false),
            )),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::TriggeringPlayer),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever a player puts a nontoken creature onto the battlefield, that player returns a land they control to its owner's hand."),
    )
}
