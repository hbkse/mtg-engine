use crate::helpers::*;
use crate::ids::TOURACHS_GATE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tourach's Gate: Enchant land you control
// Sacrifice a Thrull: Put three time counters on this Aura.
// At the beginning of your upkeep, remove a time counter from this Aura. If there are no time counters on this Aura, sacrifice it.
// Tap enchanted land: Attacking creatures you control get +2/-1 until end of turn. Activate only if enchanted land is untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TOURACHS_GATE,
        "Tourach's Gate",
        "{1}{B}{B}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Thrull").you_control(),
            )],
            vec![],
            put_counters(Objects::This, named("time"), 3),
        )
        .with_text("Sacrifice a Thrull: Put three time counters on this Aura."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("time"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().with_counter(named("time")),
                    })),
                    Effect::sacrifice(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, remove a time counter from this Aura. If there are no time counters on this Aura, sacrifice it."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::attached(), 1)],
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().you_control().attacking()),
                2,
                -1,
            ),
        )
        .with_text("Tap enchanted land: Attacking creatures you control get +2/-1 until end of turn. Activate only if enchanted land is untapped."),
    )
}
