use crate::helpers::*;
use crate::ids::GINGER_QUEEN_OF_SWEETS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Ginger, Queen of Sweets: When Ginger enters, you become the monarch.
// {2}, {T}, Sacrifice Ginger: You gain 6 life.
// At the beginning of each upkeep, if you're the monarch, create a Gingerbrute token. (It's a {1} 1/1 Food Golem artifact creature with haste, "{1}: This token can't be blocked this turn except by creatures with haste," and "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GINGER_QUEEN_OF_SWEETS,
        "Ginger, Queen of Sweets",
        "{6}",
        &["Food", "Noble"],
        6,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When Ginger enters, you become the monarch."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::gain_life(6),
        )
        .with_text("{2}, {T}, Sacrifice Ginger: You gain 6 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::you_are_the_monarch(),
            vec![],
            Effect::create_tokens(token("frc", token_ids::GINGERBRUTE_TOKEN), 1),
        )
        .with_text("At the beginning of each upkeep, if you're the monarch, create a Gingerbrute token. (It's a {1} 1/1 Food Golem artifact creature with haste, \"{1}: This token can't be blocked this turn except by creatures with haste,\" and \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
}
