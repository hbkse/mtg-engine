use crate::helpers::*;
use crate::ids::ANCIENT_BRONZE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ancient Bronze Dragon: Flying
// Whenever this creature deals combat damage to a player, roll a d20. When you do, put X +1/+1 counters on each of up to two target creatures, where X is the result.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_BRONZE_DRAGON, "Ancient Bronze Dragon", "{5}{G}{G}", &["Elder", "Dragon"], 7, 7)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(20, vec![]),
                    // Rule 706.4: a roll with no table; what follows uses its result.
                    Effect::call_amount(
                        "result",
                        Amount::SumEvents {
                            event: EventFilter::rolled_dice(Who::You),
                            window: Window::ThisResolution,
                        },
                    ),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::EachTarget,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::named("result"),
                        }),
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, roll a d20. When you do, put X +1/+1 counters on each of up to two target creatures, where X is the result."),
        )
}
