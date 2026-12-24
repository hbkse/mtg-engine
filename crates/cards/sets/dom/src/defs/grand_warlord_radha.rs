use crate::helpers::*;
use crate::ids::GRAND_WARLORD_RADHA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType::{Green, Red};

// Grand Warlord Radha: Haste
// Whenever one or more creatures you control attack, add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAND_WARLORD_RADHA,
        "Grand Warlord Radha",
        "{2}{R}{G}",
        &["Elf", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
            ),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::AnyCombination {
                    count: mtg_engine_core::effect::Amount::EventAmount,
                    options: vec![Red, Green],
                    colors_of: None,
                },
                restriction: None,
                rider: None,
                persistent: true,
            },
        )
        .with_text("Whenever one or more creatures you control attack, add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
