use crate::helpers::*;
use crate::ids::VERONICA_DISSIDENT_SCRIBE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Veronica, Dissident Scribe: Menace
// Whenever Veronica attacks, you may discard a card. If you do, draw a card.
// Whenever you discard one or more nonland cards for the first time each turn, create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(VERONICA_DISSIDENT_SCRIBE, "Veronica, Dissident Scribe", "{2}{R}", &["Human", "Artificer", "Rogue"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever Veronica attacks, you may discard a card. If you do, draw a card."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 603.2c: the first group with a nonland card this turn.
                Trigger::OneOrMore(
                    EventFilter::discarded(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land))
                        .with(EventPredicate::FirstGroupThisTurn),
                ),
                vec![],
                Effect::create_tokens(token("pip", token_ids::JUNK), 1),
            )
            .with_text("Whenever you discard one or more nonland cards for the first time each turn, create a Junk token. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
}
