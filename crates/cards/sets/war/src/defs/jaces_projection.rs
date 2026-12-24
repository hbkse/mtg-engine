use crate::helpers::*;
use crate::ids::JACES_PROJECTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace's Projection: Whenever you draw a card, put a +1/+1 counter on this creature.
// {3}{U}: Put a loyalty counter on target Jace planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACES_PROJECTION,
        "Jace's Projection",
        "{2}{U}{U}",
        &["Wizard", "Illusion"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Jace"),
            )],
            put_counters(Objects::Target(0), CounterKind::Loyalty, 1),
        )
        .with_text("{3}{U}: Put a loyalty counter on target Jace planeswalker."),
    )
}
