use crate::helpers::*;
use crate::ids::SPHINX_OF_FALSE_CONCLUSIONS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sphinx of False Conclusions: Flash Flying Whenever this creature attacks, draw a card, then discard a card. When this creature dies, if it isn't a token, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_FALSE_CONCLUSIONS,
        "Sphinx of False Conclusions",
        "{2}{U}{U}",
        &["Sphinx", "Illusion"],
        4,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::when_attacks(loot())
            .with_text("Whenever this creature attacks, draw a card, then discard a card."),
    )
    .with_ability(
        // Rule 603.10a: whether it was a token is judged as it last existed.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self().token(false)),
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Triggering,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_text(
            "When this creature dies, if it isn't a token, create a token that's a copy of it.",
        ),
    )
}
