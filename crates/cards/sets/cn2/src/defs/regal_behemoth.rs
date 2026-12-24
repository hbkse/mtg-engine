use crate::helpers::*;
use crate::ids::REGAL_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, PlayerRef};

// Regal Behemoth: Trample
// When this creature enters, you become the monarch.
// Whenever you tap a land for mana while you're the monarch, add an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_BEHEMOTH,
        "Regal Behemoth",
        "{4}{G}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::TappedForMana(land().you_control())),
                condition: Condition::you_are_the_monarch(),
            },
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
        .with_text("Whenever you tap a land for mana while you're the monarch, add an additional one mana of any color."),
    )
}
