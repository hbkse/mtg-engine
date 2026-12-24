use crate::helpers::*;
use crate::ids::COMMAND_THE_STAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Command the Stage: Create a 2/2 colorless Wizard Soldier creature token named Cadet, then put a +1/+1 counter on each other Wizard token you control. At the beginning of each upkeep, if an opponent was dealt noncombat damage last turn, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMMAND_THE_STAGE, "Command the Stage", "{2}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("fra", token_ids::CADET), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Wizard")
                            .token(true)
                            .you_control()
                            .other_than(Objects::named("created")),
                    ),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::step_begins(mtg_engine_core::turn::Step::Upkeep, Who::Any),
                Some(Condition::opponent_dealt_noncombat_damage(mtg_engine_core::event::Window::LastTurn)),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("At the beginning of each upkeep, if an opponent was dealt noncombat damage last turn, return this card from your graveyard to your hand."),
        )
}
