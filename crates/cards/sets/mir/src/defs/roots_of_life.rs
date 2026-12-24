use crate::ids::ROOTS_OF_LIFE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Roots of Life: As this enchantment enters, choose Island or Swamp.
// Whenever a land of the chosen type an opponent controls becomes tapped, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROOTS_OF_LIFE, "Roots of Life", "{1}{G}{G}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::LandType,
            &["Island", "Swamp"],
        ))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls()
                        .chosen_type(),
                ),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a land of the chosen type an opponent controls becomes tapped, you gain 1 life."),
        )
}
