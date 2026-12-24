use crate::helpers::*;
use crate::ids::QUEEN_MOTHER_RAMONDA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Queen Mother Ramonda: When Queen Mother Ramonda enters, you become the monarch.
// As long as you're the monarch, creatures with power 2 or less can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEEN_MOTHER_RAMONDA,
        "Queen Mother Ramonda",
        "{3}{W}{W}",
        &["Human", "Noble"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When Queen Mother Ramonda enters, you become the monarch."),
    )
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::you_are_the_monarch(),
        ability: Box::new(StaticAbility::Restriction {
            filter: ObjectFilter::creature().max_power(2),
            restriction: Restriction::cant_attack_player(Who::You),
        }),
    }))
}
