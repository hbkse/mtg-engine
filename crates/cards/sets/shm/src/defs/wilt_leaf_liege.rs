use crate::helpers::*;
use crate::ids::WILT_LEAF_LIEGE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wilt-Leaf Liege: Other green creatures you control get +1/+1. Other white creatures you control get +1/+1. If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILT_LEAF_LIEGE,
        "Wilt-Leaf Liege",
        "{1}{G/W}{G/W}{G/W}",
        &["Elf", "Knight"],
        4,
        4,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Green).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::White).other(),
        1,
        1,
    ))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Discarded {
            what: ObjectFilter::attached_self(),
            by_opponent: true,
        },
        instead: Instead::PutOntoBattlefield,
    }))
}
