use crate::helpers::*;
use crate::ids::LATTICE_LIBRARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Lattice Library: This enchantment enters with X study counters on it.
// When this enchantment enters and whenever you cast your first spell with {X} in its mana cost each turn, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the number of study counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LATTICE_LIBRARY, "Lattice Library", "{X}{G}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("study"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::casts_nth(Who::You, ObjectFilter::spell().x_in_mana_cost(), 1),
                ]),
                vec![],
                // Rule 608.2h: as it last existed if it has left.
                fractal_with_counters(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("study")),
                }),
            )
            .with_text("When this enchantment enters and whenever you cast your first spell with {X} in its mana cost each turn, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the number of study counters on this enchantment."),
        )
}
