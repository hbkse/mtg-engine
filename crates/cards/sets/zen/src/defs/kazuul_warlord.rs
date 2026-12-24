use crate::helpers::*;
use crate::ids::KAZUUL_WARLORD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kazuul Warlord: Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on each Ally creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZUUL_WARLORD,
        "Kazuul Warlord",
        "{4}{R}",
        &["Minotaur", "Warrior", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(
                    Objects::Matching(ObjectFilter::creature().you_control().subtype("Ally")),
                    CounterKind::PlusOnePlusOne,
                    1,
                )),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on each Ally creature you control."),
    )
}
