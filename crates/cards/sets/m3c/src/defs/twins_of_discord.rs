use crate::helpers::*;
use crate::ids::TWINS_OF_DISCORD;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Twins of Discord: Whenever you attack, choose odd or even. Creatures with mana value of that quality can't block this turn. (Zero is even.)
// Each other colorless creature you control has bloodthirst 2. (If an opponent was dealt damage this turn, that creature enters with two additional +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    // Rule 611.2c: a rule about creatures, so it covers those that arrive
    // later this turn too.
    let cant_block = |odd: u32| {
        Effect::restrict(
            Objects::Matching(ObjectFilter::creature().with(Predicate::ManaValueParity(odd))),
            Restriction::CantBlock,
        )
    };
    CardDefinition::creature(
        TWINS_OF_DISCORD,
        "Twins of Discord",
        "{7}",
        &["Eldrazi"],
        8,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::ChoiceOf(vec![cant_block(1), cant_block(0)]),
        )
        .with_text("Whenever you attack, choose odd or even. Creatures with mana value of that quality can't block this turn."),
    )
    .with_ability(have(
        creatures_you_control().colorless().other(),
        Ability::bloodthirst(2),
    ))
}
