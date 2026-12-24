use crate::helpers::*;
use crate::ids::AETHERLING;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Aetherling: {U}: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
// {U}: This creature can't be blocked this turn.
// {1}: This creature gets +1/-1 until end of turn.
// {1}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERLING,
        "Aetherling",
        "{4}{U}{U}",
        &["Shapeshifter"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // Rule 603.7c: returns only what this exiled (fixed now).
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{U}: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{U}: This creature can't be blocked this turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
            .with_text("{1}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(-1, 1))
            .with_text("{1}: This creature gets -1/+1 until end of turn."),
    )
}
