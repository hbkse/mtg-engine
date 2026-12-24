use crate::helpers::*;
use crate::ids::SKIRK_RIDGE_EXHUMER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skirk Ridge Exhumer: {B}, {T}, Discard a card: Create a 1/1 black Zombie Goblin creature token named Festering Goblin. It has "When this token dies, target creature gets -1/-1 until end of turn."
pub fn card() -> CardDefinition {
    // No Scryfall token set prints this Goblin: defined here.
    let goblin = CardDefinition::creature_token(
        "Festering Goblin",
        &[Color::Black],
        &["Zombie", "Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this token dies, target creature gets -1/-1 until end of turn."),
    );
    CardDefinition::creature(
        SKIRK_RIDGE_EXHUMER,
        "Skirk Ridge Exhumer",
        "{1}{B}",
        &["Zombie", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(goblin, 1),
        )
        .with_text("{B}, {T}, Discard a card: Create a 1/1 black Zombie Goblin creature token named Festering Goblin. It has \"When this token dies, target creature gets -1/-1 until end of turn.\""),
    )
}
