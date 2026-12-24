use crate::helpers::*;
use crate::ids::GOBLIN_SLEDDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Sledder: Sacrifice a Goblin: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_SLEDDER, "Goblin Sledder", "{R}", &["Goblin"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![sacrifice_a("Goblin")],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("Sacrifice a Goblin: Target creature gets +1/+1 until end of turn."),
        )
}
