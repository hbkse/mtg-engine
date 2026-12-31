use crate::helpers::*;
use crate::ids::SPIDER_HAM_PETER_PORKER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Spider-Ham, Peter Porker: When Spider-Ham enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Animal May-Ham — Other Spiders, Boars, Bats, Bears, Birds, Cats, Dogs, Frogs, Jackals, Lizards, Mice, Otters, Rabbits, Raccoons, Rats, Squirrels, Turtles, and Wolves you control get +1/+1.
// (Animal May-Ham is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_HAM_PETER_PORKER,
        "Spider-Ham, Peter Porker",
        "{1}{G}",
        &["Spider", "Boar", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("spm", token_ids::FOOD), 1))
            .with_text("When Spider-Ham enters, create a Food token."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .other()
            .with(Predicate::Subtype(strings(&[
                "Spider", "Boar", "Bat", "Bear", "Bird", "Cat", "Dog", "Frog", "Jackal", "Lizard",
                "Mouse", "Otter", "Rabbit", "Raccoon", "Rat", "Squirrel", "Turtle", "Wolf",
            ]))),
        1,
        1,
    ))
}
