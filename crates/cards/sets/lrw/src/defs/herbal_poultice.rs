use crate::helpers::*;
use crate::ids::HERBAL_POULTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Herbal Poultice: {3}, Sacrifice this artifact: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HERBAL_POULTICE, "Herbal Poultice", "{0}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{3}, Sacrifice this artifact: Regenerate target creature."),
    )
}
