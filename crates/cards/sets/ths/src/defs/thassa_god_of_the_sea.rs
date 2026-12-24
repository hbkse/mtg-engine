use crate::helpers::*;
use crate::ids::THASSA_GOD_OF_THE_SEA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Thassa, God of the Sea: Indestructible
// As long as your devotion to blue is less than five, Thassa isn't a creature.
// At the beginning of your upkeep, scry 1.
// {1}{U}: Target creature you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THASSA_GOD_OF_THE_SEA,
        "Thassa, God of the Sea",
        "{2}{U}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Blue], 5))
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
            .with_text("At the beginning of your upkeep, scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}{U}: Target creature you control can't be blocked this turn."),
    )
}
