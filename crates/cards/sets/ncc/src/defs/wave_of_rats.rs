use crate::ids::WAVE_OF_RATS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Wave of Rats: Trample
// When this creature dies, if it dealt combat damage to a player this turn, return it to the battlefield under its owner's control.
// Blitz {4}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAVE_OF_RATS, "Wave of Rats", "{3}{B}", &["Rat"], 4, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Rule 603.4: an intervening "if", about the creature it was.
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).events_this_turn(
                        EventFilter::player_dealt_damage(Who::Any, Some(true)),
                        EventRole::Source,
                    ),
                },
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this creature dies, if it dealt combat damage to a player this turn, return it to the battlefield under its owner's control."),
        )
        .blitz("{4}{B}")
}
