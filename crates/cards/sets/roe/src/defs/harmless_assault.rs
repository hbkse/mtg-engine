use crate::ids::HARMLESS_ASSAULT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harmless Assault: Prevent all combat damage that would be dealt this turn by attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARMLESS_ASSAULT, "Harmless Assault", "{2}{W}{W}").spell(
        vec![],
        // Rules 615.1a, 611.2c: covers creatures that arrive attacking later.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().attacking()),
            amount: Default::default(),
            then: None,
        })]),
    )
}
