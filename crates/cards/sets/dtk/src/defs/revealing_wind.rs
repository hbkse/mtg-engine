use crate::ids::REVEALING_WIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Revealing Wind: Prevent all combat damage that would be dealt this turn. You may look at each face-down creature that's attacking or blocking.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVEALING_WIND, "Revealing Wind", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::LookAt {
                what: Objects::Matching(ObjectFilter::creature().face_down(true).any_of(vec![
                    ObjectFilter::creature().attacking(),
                    ObjectFilter::creature().is_blocking(),
                ])),
                player: PlayerRef::Controller,
            },
        ]),
    )
}
