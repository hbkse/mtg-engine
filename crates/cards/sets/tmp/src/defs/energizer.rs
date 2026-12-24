use crate::helpers::*;
use crate::ids::ENERGIZER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Energizer: {2}, {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENERGIZER, "Energizer", "{4}", &["Juggernaut"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("{2}, {T}: Put a +1/+1 counter on this creature."),
        )
}
