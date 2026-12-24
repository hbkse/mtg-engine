use crate::helpers::*;
use crate::ids::VORACIOUS_FELL_BEAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Voracious Fell Beast: Flying
// When this creature enters, each opponent sacrifices a creature of their choice. Create a Food token for each creature sacrificed this way. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_FELL_BEAST,
        "Voracious Fell Beast",
        "{4}{B}{B}",
        &["Drake", "Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltr", token_ids::FOOD),
                Amount::named("sacrificed"),
            ),
        ]))
        .with_text("When this creature enters, each opponent sacrifices a creature of their choice. Create a Food token for each creature sacrificed this way."),
    )
}
