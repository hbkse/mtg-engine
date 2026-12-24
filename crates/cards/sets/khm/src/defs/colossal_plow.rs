use crate::ids::COLOSSAL_PLOW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Colossal Plow: Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn, you don't lose this mana as steps and phases end.
// Crew 6
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLOSSAL_PLOW, "Colossal Plow", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::ProduceMana {
                        mana: ManaProduce::Fixed(vec![ManaType::White; 3]),
                        restriction: None,
                        rider: None,
                        persistent: true,
                    },
                    Effect::gain_life(3),
                ]),
            )
            .with_text("Whenever this Vehicle attacks, add {W}{W}{W} and you gain 3 life. Until end of turn, you don't lose this mana as steps and phases end."),
        )
        .with_ability(Ability::crew(6))
}
