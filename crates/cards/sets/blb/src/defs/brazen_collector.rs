use crate::ids::BRAZEN_COLLECTOR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Brazen Collector: First strike
// Whenever this creature attacks, add {R}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_COLLECTOR,
        "Brazen Collector",
        "{1}{R}",
        &["Raccoon", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Red]),
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Whenever this creature attacks, add {R}. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
