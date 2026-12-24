use crate::helpers::*;
use crate::ids::TROLLBRED_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Trollbred Guardian: {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Each creature you control with a +1/+1 counter on it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROLLBRED_GUARDIAN,
        "Trollbred Guardian",
        "{4}{G}",
        &["Troll", "Frog", "Warrior"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}")], vec![], Effect::adapt(2))
            .with_text("{2}{G}: Adapt 2."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
}
