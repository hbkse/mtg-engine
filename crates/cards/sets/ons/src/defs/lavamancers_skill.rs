use crate::helpers::*;
use crate::ids::LAVAMANCERS_SKILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lavamancer's Skill: Enchant creature
// Enchanted creature has "{T}: This creature deals 1 damage to target creature."
// As long as enchanted creature is a Wizard, it has "{T}: This creature deals 2 damage to target creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LAVAMANCERS_SKILL,
        "Lavamancer's Skill",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature."),
    ))
    .with_ability(have(
        ObjectFilter::attached().subtype("Wizard"),
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{T}: This creature deals 2 damage to target creature."),
    ))
}
