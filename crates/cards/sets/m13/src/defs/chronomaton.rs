use crate::helpers::*;
use crate::ids::CHRONOMATON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Objects;

// Chronomaton: {1}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHRONOMATON, "Chronomaton", "{1}", &["Golem"], 1, 1)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("{1}, {T}: Put a +1/+1 counter on this creature."),
        )
}
