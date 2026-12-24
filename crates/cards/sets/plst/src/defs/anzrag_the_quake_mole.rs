use crate::helpers::*;
use crate::ids::ANZRAG_THE_QUAKE_MOLE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Anzrag, the Quake-Mole: Whenever Anzrag becomes blocked, untap each creature you control. After this phase, there is an additional combat phase.
// {3}{R}{R}{G}{G}: Anzrag must be blocked each combat this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANZRAG_THE_QUAKE_MOLE,
        "Anzrag, the Quake-Mole",
        "{2}{R}{G}",
        &["Mole", "God"],
        8,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                // Rule 500.8.
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever Anzrag becomes blocked, untap each creature you control. After this phase, there is an additional combat phase."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}{R}{G}{G}")],
            vec![],
            // Rule 509.1c.
            Effect::restrict(Objects::This, Restriction::must_be_blocked_if_able()),
        )
        .with_text("{3}{R}{R}{G}{G}: Anzrag must be blocked each combat this turn if able."),
    )
}
