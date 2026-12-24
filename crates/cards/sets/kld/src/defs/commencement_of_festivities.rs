use crate::ids::COMMENCEMENT_OF_FESTIVITIES;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Commencement of Festivities: Prevent all combat damage that would be dealt to players this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        COMMENCEMENT_OF_FESTIVITIES,
        "Commencement of Festivities",
        "{1}{G}",
    )
    .spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: Some(Who::Any),
            from: None,
            amount: Default::default(),
            then: None,
        })]),
    )
}
