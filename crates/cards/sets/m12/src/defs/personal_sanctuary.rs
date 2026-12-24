use crate::ids::PERSONAL_SANCTUARY;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Personal Sanctuary: During your turn, prevent all damage that would be dealt to you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PERSONAL_SANCTUARY, "Personal Sanctuary", "{2}{W}").with_ability(
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(Who::You),
                from: None,
                amount: Default::default(),
                then: None,
            },
        ),
    )
}
