use crate::helpers::*;
use crate::ids::TYRANT_GUARD;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Hexproof, Indestructible},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tyrant Guard: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Shieldwall — Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRANT_GUARD,
        "Tyrant Guard",
        "{X}{2}{G}",
        &["Tyranid"],
        3,
        3,
    )
    .ravenous()
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                // Rule 611.2c: the set is fixed as the ability resolves.
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().with_any_counter()),
                    Hexproof,
                ),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().with_any_counter()),
                    Indestructible,
                ),
            ]),
        )
        .with_text("Shieldwall — Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end of turn."),
    )
}
