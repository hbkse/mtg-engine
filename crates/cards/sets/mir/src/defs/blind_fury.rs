use crate::ids::BLIND_FURY;
use mtg_engine_core::ability::{Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Blind Fury: All creatures lose trample until end of turn. If a creature would deal combat damage to a creature this turn, it deals double that damage to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLIND_FURY, "Blind Fury", "{2}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Trample],
                    ..Default::default()
                }),
            ),
            Effect::this_turn_only(StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::creature(),
                    opponents_only: false,
                    combat: Some(true),
                    to: Some(ObjectFilter::creature()),
                    to_player: None,
                },
                instead: Instead::Double,
            }),
        ]),
    )
}
