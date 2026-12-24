use crate::helpers::*;
use crate::ids::MAGMAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magmaw: {1}, Sacrifice a nonland permanent: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGMAW, "Magmaw", "{3}{R}{R}", &["Elemental"], 4, 4).with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(nonland_permanent())],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "{1}, Sacrifice a nonland permanent: This creature deals 1 damage to any target.",
        ),
    )
}
