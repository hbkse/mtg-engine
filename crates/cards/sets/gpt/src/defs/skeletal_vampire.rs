use crate::helpers::*;
use crate::ids::SKELETAL_VAMPIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skeletal Vampire: Flying
// When this creature enters, create two 1/1 black Bat creature tokens with flying.
// {3}{B}{B}, Sacrifice a Bat: Create two 1/1 black Bat creature tokens with flying.
// Sacrifice a Bat: Regenerate this creature.
pub fn card() -> CardDefinition {
    let bat = || ObjectFilter::permanent().subtype("Bat").you_control();
    let bats = || Effect::create_tokens(token("gpt", token_ids::BAT_1_1_BLACK), 2);
    CardDefinition::creature(
        SKELETAL_VAMPIRE,
        "Skeletal Vampire",
        "{4}{B}{B}",
        &["Vampire", "Skeleton"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::when_enters(bats()).with_text(
        "When this creature enters, create two 1/1 black Bat creature tokens with flying.",
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}{B}"), Cost::SacrificeMatching(bat())],
            vec![],
            bats(),
        )
        .with_text(
            "{3}{B}{B}, Sacrifice a Bat: Create two 1/1 black Bat creature tokens with flying.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(bat())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice a Bat: Regenerate this creature."),
    )
}
