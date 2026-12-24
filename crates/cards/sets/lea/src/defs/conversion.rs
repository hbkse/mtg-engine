use crate::helpers::*;
use crate::ids::CONVERSION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Conversion: At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
// All Mountains are Plains.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONVERSION, "Conversion", "{2}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W}{W}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}."),
        )
        // Rule 305.7: setting a land's subtype removes its other land types
        // and abilities and gives it the Plains' mana ability.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().subtype("Mountain"),
            changes: CharacteristicChanges {
                set_subtypes: Some(strings(&["Plains"])),
                ..Default::default()
            },
        }))
}
