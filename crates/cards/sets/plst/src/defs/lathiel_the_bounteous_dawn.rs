use crate::helpers::*;
use crate::ids::LATHIEL_THE_BOUNTEOUS_DAWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Lathiel, the Bounteous Dawn: Lifelink
// At the beginning of each end step, if you gained life this turn, distribute up to that many +1/+1 counters among any number of other target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATHIEL_THE_BOUNTEOUS_DAWN,
        "Lathiel, the Bounteous Dawn",
        "{2}{G}{W}",
        &["Unicorn"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        // Rules 603.3d / 601.2d: divided as the ability is put on the stack.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![
                TargetSpec::creature()
                    .other()
                    .divided_up_to_amount(Amount::life_gained_this_turn()),
            ],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("At the beginning of each end step, if you gained life this turn, distribute up to that many +1/+1 counters among any number of other target creatures."),
    )
}
