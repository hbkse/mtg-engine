use crate::ids::EXOTIC_ORCHARD;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Exotic Orchard: {T}: Add one mana of any color that a land an opponent controls could produce.
pub fn card() -> CardDefinition {
    CardDefinition::land(EXOTIC_ORCHARD, "Exotic Orchard").with_ability(Ability::Activated(
        ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::could_produce(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                    true,
                )),
            )
        },
    ))
}
