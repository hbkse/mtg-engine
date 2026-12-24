use crate::helpers::*;
use crate::ids::GREAT_HALL_OF_THE_CITADEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Great Hall of the Citadel: {T}: Add {C}.
// {1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast legendary spells.
pub fn card() -> CardDefinition {
    CardDefinition::land(GREAT_HALL_OF_THE_CITADEL, "Great Hall of the Citadel")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(2)),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().supertype(Supertype::Legendary)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
