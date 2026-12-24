use crate::helpers::*;
use crate::ids::DE_EVOLVE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// De-evolve: Enchant creature
// Enchanted creature gets -4/-0, can't block, and is a Salamander. (It loses all other creature types.)
// Threshold — At the beginning of each upkeep, if there are seven or more cards in your graveyard, exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DE_EVOLVE, "De-evolve", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-4),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        }))
        // Rule 205.1a: it loses its other creature types.
        .with_ability(becomes(CharacteristicChanges {
            set_subtypes: Some(strings(&["Salamander"])),
            ..Default::default()
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                threshold(),
                vec![],
                Effect::exile(Objects::Attached),
            )
            .with_text("Threshold — At the beginning of each upkeep, if there are seven or more cards in your graveyard, exile enchanted creature."),
        )
}
