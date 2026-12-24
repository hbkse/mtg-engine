use crate::helpers::*;
use crate::ids::VERDANT_OUTRIDER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Verdant Outrider: {1}{G}: This creature can't be blocked by creatures with power 2 or less this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDANT_OUTRIDER,
        "Verdant Outrider",
        "{2}{G}",
        &["Human", "Knight"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
            ),
        )
        .with_text(
            "{1}{G}: This creature can't be blocked by creatures with power 2 or less this turn.",
        ),
    )
}
