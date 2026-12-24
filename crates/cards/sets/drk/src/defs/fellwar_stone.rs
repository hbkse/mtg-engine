use crate::ids::FELLWAR_STONE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Fellwar Stone: {T}: Add one mana of any color that a land an opponent controls could produce.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FELLWAR_STONE, "Fellwar Stone", "{2}").with_ability(
        Ability::Activated(ActivatedAbility {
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
        }),
    )
}
