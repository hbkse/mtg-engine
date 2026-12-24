use crate::helpers::*;
use crate::ids::SMAUG_THE_IMPENETRABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Smaug the Impenetrable: Flying, indestructible, haste
// Whenever Smaug is dealt noncombat damage, create that many Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMAUG_THE_IMPENETRABLE,
        "Smaug the Impenetrable",
        "{5}{B}{R}",
        &["Dragon"],
        8,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Indestructible, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all the damage dealt to it at once.
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(false)),
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("hob", token_ids::TREASURE),
                Amount::EventAmount,
            ),
        )
        .with_text("Whenever Smaug is dealt noncombat damage, create that many Treasure tokens."),
    )
}
