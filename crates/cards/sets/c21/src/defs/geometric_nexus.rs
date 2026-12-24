use crate::helpers::*;
use crate::ids::GEOMETRIC_NEXUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Geometric Nexus: Whenever a player casts an instant or sorcery spell, put a number of charge counters on this artifact equal to that spell's mana value.
// {6}, {T}, Remove all charge counters from this artifact: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of charge counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GEOMETRIC_NEXUS, "Geometric Nexus", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, instant_or_sorcery_spell()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: that_spells_mana_value(),
                },
            )
            .with_text("Whenever a player casts an instant or sorcery spell, put a number of charge counters on this artifact equal to that spell's mana value."),
        )
        // Rules 122.1 / 107.3c: "all" is fixed as it's activated, before
        // the costs are paid: X is the number removed.
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap, Cost::RemoveXCounters(named("charge"))],
                vec![],
                fractal_with_counters(Amount::X),
            )
            .with_x_is(charge_counters())
            .with_text("{6}, {T}, Remove all charge counters from this artifact: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of charge counters removed this way."),
        )
}
