use crate::helpers::*;
use crate::ids::GILANRA_CALLER_OF_WIREWOOD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRider, ManaType::Green};
use mtg_engine_core::target::ObjectFilter;

// Gilanra, Caller of Wirewood: {T}: Add {G}. When you spend this mana to cast a spell with mana value 6 or greater, draw a card.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILANRA_CALLER_OF_WIREWOOD,
        "Gilanra, Caller of Wirewood",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Green]),
            restriction: None,
            rider: Some(ManaRider::WhenSpent {
                spells: ObjectFilter::spell().min_mana_value(6),
                effect: Box::new(Effect::draw(1)),
                on_ability: None,
                this_turn: false,
            }),
            persistent: false,
        })
        .with_text("{T}: Add {G}. When you spend this mana to cast a spell with mana value 6 or greater, draw a card."),
    )
    .with_keywords(&[Keyword::Partner])
}
