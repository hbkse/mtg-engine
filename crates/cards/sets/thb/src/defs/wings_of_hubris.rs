use crate::helpers::*;
use crate::ids::WINGS_OF_HUBRIS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wings of Hubris: Equipped creature has flying.
// Sacrifice this Equipment: Equipped creature can't be blocked this turn. Sacrifice it at the beginning of the next end step.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WINGS_OF_HUBRIS, "Wings of Hubris", "{2}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::restrict(Objects::Attached, Restriction::CantBeBlocked),
                    at_next_end_step(Effect::sacrifice(Objects::Attached)),
                ]),
            )
            .with_text("Sacrifice this Equipment: Equipped creature can't be blocked this turn. Sacrifice it at the beginning of the next end step."),
        )
}
