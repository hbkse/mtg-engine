use crate::helpers::*;
use crate::ids::ANGUS_MACKENZIE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Angus Mackenzie: {G}{W}{U}, {T}: Prevent all combat damage that would be dealt this turn. Activate only before the combat damage step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGUS_MACKENZIE,
        "Angus Mackenzie",
        "{G}{W}{U}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::BeforeCombatDamageStep),
            ..ActivatedAbility::new(
                vec![mana("{G}{W}{U}"), Cost::Tap],
                vec![],
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: None,
                    amount: Default::default(),
                    then: None,
                })]),
            )
        })
        .with_text("{G}{W}{U}, {T}: Prevent all combat damage that would be dealt this turn. Activate only before the combat damage step."),
    )
}
