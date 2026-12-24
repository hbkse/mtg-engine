use crate::helpers::*;
use crate::ids::BLUNT_THE_ASSAULT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blunt the Assault: You gain 1 life for each creature on the battlefield. Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLUNT_THE_ASSAULT, "Blunt the Assault", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::creature()),
            },
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        ]),
    )
}
