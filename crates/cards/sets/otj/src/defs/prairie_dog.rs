use crate::helpers::*;
use crate::ids::PRAIRIE_DOG;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Lifelink, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Prairie Dog: Lifelink
// At the beginning of your end step, if you haven't cast a spell from your hand this turn, put a +1/+1 counter on this creature.
// {4}{W}: Until end of turn, if you would put one or more +1/+1 counters on a creature you control, put that many plus one +1/+1 counters on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRAIRIE_DOG, "Prairie Dog", "{1}{W}", &["Squirrel"], 2, 2)
        .with_keywords(&[Lifelink])
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                no_spell_from_hand_this_turn(),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}")],
                vec![],
                // Rule 611.2c: it changes the rules for the rest of the turn,
                // so it covers creatures that arrive later.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::counters_put(
                        creatures_you_control(),
                        Some(CounterKind::PlusOnePlusOne),
                        Who::You,
                    ),
                    instead: Instead::plus(1),
                })]),
            )
            .with_text("{4}{W}: Until end of turn, if you would put one or more +1/+1 counters on a creature you control, put that many plus one +1/+1 counters on it instead."),
        )
}
