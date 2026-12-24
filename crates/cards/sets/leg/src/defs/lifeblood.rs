use crate::ids::LIFEBLOOD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lifeblood: Whenever a Mountain an opponent controls becomes tapped, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFEBLOOD, "Lifeblood", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(
                ObjectFilter::permanent()
                    .subtype("Mountain")
                    .opponent_controls(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a Mountain an opponent controls becomes tapped, you gain 1 life."),
    )
}
