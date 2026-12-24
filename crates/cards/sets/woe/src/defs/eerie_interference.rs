use crate::ids::EERIE_INTERFERENCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Eerie Interference: Prevent all damage that would be dealt to you and creatures you control this turn by creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EERIE_INTERFERENCE, "Eerie Interference", "{2}{W}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, covering creatures that arrive later too.
        Effect::grant_player_abilities(vec![
            Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(Who::You),
                from: Some(ObjectFilter::creature()),
                amount: Default::default(),
                then: None,
            }),
            Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::creature().you_control()),
                to_player: None,
                from: Some(ObjectFilter::creature()),
                amount: Default::default(),
                then: None,
            }),
        ]),
    )
}
