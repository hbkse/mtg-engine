use crate::helpers::*;
use crate::ids::CRYPTCALLER_CHARIOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cryptcaller Chariot: Menace
// Whenever you discard one or more cards, create that many tapped 2/2 black Zombie creature tokens.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYPTCALLER_CHARIOT, "Cryptcaller Chariot", "{3}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                // The discarded cards are the matched objects, which is what
                // "that many" counts (603.2c).
                Trigger::OneOrMore(
                    EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
                ),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("dft", token_ids::ZOMBIE_2_2_BLACK)),
                    count: Amount::EventAmount,
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever you discard one or more cards, create that many tapped 2/2 black Zombie creature tokens."),
        )
        .with_ability(Ability::crew(2))
}
