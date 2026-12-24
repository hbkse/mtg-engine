use crate::helpers::*;
use crate::ids::THWART_THE_ENEMY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Thwart the Enemy: Prevent all damage that would be dealt this turn by creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THWART_THE_ENEMY, "Thwart the Enemy", "{2}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers creatures that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: None,
            from: Some(opponents_creatures()),
            amount: Default::default(),
            then: None,
        })]),
    )
}
