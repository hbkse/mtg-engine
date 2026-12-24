use crate::helpers::ANY_COLOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

/// Meteorite: a colorless artifact token with "When Meteorite enters, it deals
/// 2 damage to any target" and "{T}: Add one mana of any color."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Meteorite", &[])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("When Meteorite enters the battlefield, it deals 2 damage to any target."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
