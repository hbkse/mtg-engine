use crate::helpers::*;
use crate::ids::MARSH_FLITTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Marsh Flitter: Flying
// When this creature enters, create two 1/1 black Goblin Rogue creature tokens.
// Sacrifice a Goblin: This creature has base power and toughness 3/3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSH_FLITTER,
        "Marsh Flitter",
        "{3}{B}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("lrw", token_ids::GOBLIN_ROGUE),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 black Goblin Rogue creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Goblin"),
            )],
            vec![],
            Effect::set_base_power_toughness(
                Objects::This,
                Amount::Fixed(3),
                Amount::Fixed(3),
                true,
            ),
        )
        .with_text(
            "Sacrifice a Goblin: This creature has base power and toughness 3/3 until end of turn.",
        ),
    )
}
