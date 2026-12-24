use crate::helpers::*;
use crate::ids::RING_OF_MARUF;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ring of Ma'rûf: {5}, {T}, Exile this artifact: The next time you would draw a card this turn, instead put a card you own from outside the game into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_MARUF, "Ring of Ma'rûf", "{5}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Draw {
                    who: Who::You,
                    condition: None,
                    already_drawn: 0,
                },
                instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                    Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any)),
                )))),
            })]),
        )
        .with_text("{5}, {T}, Exile this artifact: The next time you would draw a card this turn, instead put a card you own from outside the game into your hand."),
    )
}
