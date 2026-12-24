use crate::helpers::{mana, plus_one_counter_on};
use crate::ids::CURSED_WOMBAT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cursed Wombat: {2}{B}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Permanents you control have "Whenever one or more +1/+1 counters are put on this permanent, put an additional +1/+1 counter on it. This ability triggers only once each turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CURSED_WOMBAT, "Cursed Wombat", "{B}{G}", &["Nightmare", "Wombat"], 2, 3)
        .with_ability(
            Ability::activated(vec![mana("{2}{B}{G}")], vec![], Effect::adapt(2))
                .with_text("{2}{B}{G}: Adapt 2."),
        )
        // Each permanent has its own instance, which triggers once each turn
        // (rule 603.2h).
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().you_control(),
            ability: Box::new(
                Ability::triggered_once_per_turn(
                    Trigger::counters_put(
                        ObjectFilter::attached_self(),
                        CounterKind::PlusOnePlusOne,
                        Who::Any,
                    ),
                    vec![],
                    plus_one_counter_on(Objects::This),
                )
                .with_text("Whenever one or more +1/+1 counters are put on this permanent, put an additional +1/+1 counter on it. This ability triggers only once each turn."),
            ),
        }))
}
