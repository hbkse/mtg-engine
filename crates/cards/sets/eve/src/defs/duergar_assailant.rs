use crate::ids::DUERGAR_ASSAILANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Duergar Assailant: Sacrifice this creature: It deals 1 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUERGAR_ASSAILANT,
        "Duergar Assailant",
        "{R/W}",
        &["Dwarf", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(1, 0),
        )
        .with_text(
            "Sacrifice this creature: It deals 1 damage to target attacking or blocking creature.",
        ),
    )
}
