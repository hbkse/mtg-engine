use crate::helpers::*;
use crate::ids::DREADFUL_APATHY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dreadful Apathy: Enchant creature
// Enchanted creature can't attack or block.
// {2}{W}: Exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DREADFUL_APATHY,
        "Dreadful Apathy",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("{2}{W}: Exile enchanted creature."),
    )
}
