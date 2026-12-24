use crate::helpers::*;
use crate::ids::METEORITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Meteorite: When this artifact enters, it deals 2 damage to any target.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(METEORITE, "Meteorite", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("When this artifact enters, it deals 2 damage to any target."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
