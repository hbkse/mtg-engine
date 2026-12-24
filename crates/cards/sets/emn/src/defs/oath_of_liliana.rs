use crate::helpers::*;
use crate::ids::OATH_OF_LILIANA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Oath of Liliana: When Oath of Liliana enters, each opponent sacrifices a creature of their choice.
// At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_LILIANA, "Oath of Liliana", "{2}{B}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            })
            .with_text("When Oath of Liliana enters, each opponent sacrifices a creature of their choice."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(EventFilter::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Planeswalker)
                        .you_control(),
                )),
                vec![],
                Effect::create_tokens(token("emn", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, create a 2/2 black Zombie creature token."),
        )
}
