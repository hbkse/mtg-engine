use crate::ids::KELDON_TWILIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Keldon Twilight: At the beginning of each player's end step, if no creatures attacked this turn, that player sacrifices a creature of their choice that they controlled since the beginning of the turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KELDON_TWILIGHT, "Keldon Twilight", "{1}{B}{R}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rule 603.4: "if no creatures attacked this turn" (508.1).
            Condition::Not(Box::new(Condition::happened_this_turn(
                EventFilter::attacked(Who::Any),
            ))),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature().controlled_since_turn_began(true),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each player's end step, if no creatures attacked this turn, that player sacrifices a creature of their choice that they controlled since the beginning of the turn."),
    )
}
