use crate::helpers::*;
use crate::ids::ESIX_FRACTAL_BLOOM;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::Flying, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Esix, Fractal Bloom: Flying
// The first time you would create one or more tokens during each of your turns, you may instead choose a creature other than Esix and create that many tokens that are copies of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESIX_FRACTAL_BLOOM,
        "Esix, Fractal Bloom",
        "{4}{G}{U}",
        &["Fractal"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    // Rules 614.1a / 707.2: an optional replacement, the creature (anyone's)
    // chosen as it's applied, not targeted.
    .with_ability(Ability::as_long_as(
        Condition::All(vec![Condition::YourTurn, first_token_creation_this_turn()]),
        StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::Any,
                what: Some(ObjectFilter::permanent().you_own()),
            },
            instead: Instead::Optional(Box::new(Instead::CreateCopiesOfChosen(
                ObjectFilter::creature().other(),
            ))),
        },
    ))
}
