use crate::helpers::*;
use crate::ids::RESPITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Respite: Prevent all combat damage that would be dealt this turn. You gain 1 life for each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESPITE, "Respite", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::creature().attacking()),
            },
        ]),
    )
}
