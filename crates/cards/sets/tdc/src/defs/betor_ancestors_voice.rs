use crate::helpers::*;
use crate::ids::BETOR_ANCESTORS_VOICE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Betor, Ancestor's Voice: Flying, lifelink
// At the beginning of your end step, put a number of +1/+1 counters on up to one other target creature you control equal to the amount of life you gained this turn. Return up to one target creature card with mana value less than or equal to the amount of life you lost this turn from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BETOR_ANCESTORS_VOICE, "Betor, Ancestor's Voice", "{2}{W}{B}{G}", &["Spirit", "Dragon"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![
                    TargetSpec::object(creatures_you_control().other()).optional(),
                    TargetSpec::object(creature_card_in_your_graveyard().max_mana_value_amount(
                        Amount::SumEvents {
                            event: EventFilter::life_lost(Who::You),
                            window: Window::ThisTurn,
                        },
                    ))
                    .optional(),
                ],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::life_gained_this_turn(),
                    },
                    Effect::put_onto_battlefield(Objects::Target(1)),
                ]),
            )
            .with_text("At the beginning of your end step, put a number of +1/+1 counters on up to one other target creature you control equal to the amount of life you gained this turn. Return up to one target creature card with mana value less than or equal to the amount of life you lost this turn from your graveyard to the battlefield."),
        )
}
