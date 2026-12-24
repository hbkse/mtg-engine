use crate::ids::MOGG_RAIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mogg Raider: Sacrifice a Goblin: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_RAIDER, "Mogg Raider", "{R}", &["Goblin"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Goblin").you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 1, 1),
        )
        .with_text("Sacrifice a Goblin: Target creature gets +1/+1 until end of turn."),
    )
}
