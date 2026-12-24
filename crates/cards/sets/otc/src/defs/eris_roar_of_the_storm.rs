use crate::helpers::*;
use crate::ids::ERIS_ROAR_OF_THE_STORM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eris, Roar of the Storm: This spell costs {2} less to cast for each different mana value among instant and sorcery cards in your graveyard.
// Flying, prowess
// Whenever you cast your second spell each turn, create a 4/4 red Dragon Elemental creature token with flying and prowess.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERIS_ROAR_OF_THE_STORM,
        "Eris, Roar of the Storm",
        "{8}{U}{R}",
        &["Elemental", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
            what: Aggregate::DistinctManaValues,
        }),
        2,
    )))
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::create_tokens(token("otc", token_ids::DRAGON_ELEMENTAL), 1),
        )
        .with_text("Whenever you cast your second spell each turn, create a 4/4 red Dragon Elemental creature token with flying and prowess."),
    )
}
