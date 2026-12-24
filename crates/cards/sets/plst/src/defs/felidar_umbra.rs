use crate::helpers::*;
use crate::ids::FELIDAR_UMBRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Felidar Umbra: Enchant creature
// Enchanted creature has lifelink.
// {1}{W}: Attach this Aura to target creature you control.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FELIDAR_UMBRA,
        "Felidar Umbra",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("{1}{W}: Attach this Aura to target creature you control."),
    )
    .with_ability(Ability::umbra_armor())
}
