use crate::helpers::*;
use crate::ids::TOWER_OF_CALAMITIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tower of Calamities: {8}, {T}: This artifact deals 12 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_CALAMITIES, "Tower of Calamities", "{4}").with_ability(
        Ability::activated(
            vec![mana("{8}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(12, 0),
        )
        .with_text("{8}, {T}: This artifact deals 12 damage to target creature."),
    )
}
