use crate::helpers::*;
use crate::ids::UNDERMOUNTAIN_ADVENTURER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Undermountain Adventurer: Vigilance
// When this creature enters, you take the initiative.
// {T}: Add {G}{G}. If you've completed a dungeon, add six {G} instead.
pub fn card() -> CardDefinition {
    let green = |n: usize| Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; n]));
    CardDefinition::creature(
        UNDERMOUNTAIN_ADVENTURER,
        "Undermountain Adventurer",
        "{3}{G}",
        &["Giant", "Warrior"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
    .with_ability(tap_mana_ability(Effect::if_else(
        Condition::completed_dungeon(None),
        green(6),
        green(2),
    )))
}
