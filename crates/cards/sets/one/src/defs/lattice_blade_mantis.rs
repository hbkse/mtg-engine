use crate::helpers::*;
use crate::ids::LATTICE_BLADE_MANTIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Lattice-Blade Mantis: This creature enters with two oil counters on it.
// Whenever this creature attacks, you may remove an oil counter from it. If you do, untap it and it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATTICE_BLADE_MANTIS,
        "Lattice-Blade Mantis",
        "{3}{G}",
        &["Phyrexian", "Insect"],
        4,
        3,
    )
    .with_ability(enters_with_oil(2))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: oil(),
                        count: Amount::Fixed(1),
                    }.named("counters"),
                    // "If you do": a counter was removed.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("counters"),
                            n: 1,
                        },
                        Effect::seq(vec![Effect::Untap(Objects::This), Effect::pump_self(1, 1)]),
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature attacks, you may remove an oil counter from it. If you do, untap it and it gets +1/+1 until end of turn."),
    )
}
