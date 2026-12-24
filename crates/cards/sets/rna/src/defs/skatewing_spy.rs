use crate::helpers::*;
use crate::ids::SKATEWING_SPY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Skatewing Spy: {5}{U}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Each creature you control with a +1/+1 counter on it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKATEWING_SPY,
        "Skatewing Spy",
        "{3}{U}",
        &["Vedalken", "Rogue", "Mutant"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Mana(cost("{5}{U}"))], vec![], Effect::adapt(2))
            .with_text("{5}{U}: Adapt 2."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Flying)),
    }))
}
