use crate::helpers::*;
use crate::ids::THE_SCORPION_GOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// The Scorpion God: Whenever a creature with a -1/-1 counter on it dies, draw a card.
// {1}{B}{R}: Put a -1/-1 counter on another target creature.
// When The Scorpion God dies, return it to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SCORPION_GOD, "The Scorpion God", "{3}{B}{R}", &["God"], 6, 5).legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature with a -1/-1 counter on it dies, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{R}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("{1}{B}{R}: Put a -1/-1 counter on another target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            at_next_end_step(Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("When The Scorpion God dies, return it to its owner's hand at the beginning of the next end step."),
    )
}
