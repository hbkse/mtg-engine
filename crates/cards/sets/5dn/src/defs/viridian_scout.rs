use crate::helpers::*;
use crate::ids::VIRIDIAN_SCOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Viridian Scout: {2}{G}, Sacrifice this creature: It deals 2 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_SCOUT,
        "Viridian Scout",
        "{3}{G}",
        &["Elf", "Warrior", "Scout"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(2, 0),
        )
        .with_text(
            "{2}{G}, Sacrifice this creature: It deals 2 damage to target creature with flying.",
        ),
    )
}
