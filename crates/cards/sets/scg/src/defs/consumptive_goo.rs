use crate::helpers::*;
use crate::ids::CONSUMPTIVE_GOO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Consumptive Goo: {2}{B}{B}: Target creature gets -1/-1 until end of turn. Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSUMPTIVE_GOO,
        "Consumptive Goo",
        "{B}{B}",
        &["Ooze"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}{B}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, -1, -1),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text("{2}{B}{B}: Target creature gets -1/-1 until end of turn. Put a +1/+1 counter on this creature."),
    )
}
