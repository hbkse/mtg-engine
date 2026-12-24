use crate::ids::ZURAN_ORB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Zuran Orb: Sacrifice a land: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ZURAN_ORB, "Zuran Orb", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Sacrifice a land: You gain 2 life."),
    )
}
