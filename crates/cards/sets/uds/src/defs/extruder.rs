use crate::helpers::*;
use crate::ids::EXTRUDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extruder: Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// Sacrifice an artifact: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXTRUDER, "Extruder", "{4}", &["Juggernaut"], 4, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::echo("{4}"))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )],
                vec![TargetSpec::creature()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Sacrifice an artifact: Put a +1/+1 counter on target creature."),
        )
}
