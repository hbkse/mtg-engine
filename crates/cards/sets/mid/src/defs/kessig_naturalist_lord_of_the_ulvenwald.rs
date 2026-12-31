use crate::helpers::*;
use crate::ids::KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::*;

// Kessig Naturalist: Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end.
// Daybound
// // Lord of the Ulvenwald: Other Wolves and Werewolves you control get +1/+1.
// Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD, "Kessig Naturalist", "{R}{G}", &["Human", "Werewolf"], 2, 2)
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: vec![ManaType::Red, ManaType::Green],
                count: 1,
            },
            restriction: None,
            rider: None,
            persistent: true,
        },
    )
    .with_text("Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(KESSIG_NATURALIST_LORD_OF_THE_ULVENWALD, "Lord of the Ulvenwald", "", &["Werewolf"], 3, 3)
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_ability(Ability::anthem(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])).other(), 1, 1))
        .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: vec![ManaType::Red, ManaType::Green],
                count: 1,
            },
            restriction: None,
            rider: None,
            persistent: true,
        },
    )
    .with_text("Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as steps and phases end."))
        .with_ability(Ability::nightbound()),
    )
}
