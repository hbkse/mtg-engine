use crate::helpers::*;
use crate::ids::FOG_OF_WAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fog of War: You gain 1 life for each creature on the battlefield. Prevent all combat damage that would be dealt this turn by creatures with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOG_OF_WAR, "Fog of War", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::creature().for_any_player()),
            },
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too; each
            // creature's power is checked as the damage would be dealt.
            Effect::GrantPlayerAbilities {
                about: None,
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: Some(ObjectFilter::creature().max_power(3)),
                    amount: Default::default(),
                    then: None,
                })],
            },
        ]),
    )
}
