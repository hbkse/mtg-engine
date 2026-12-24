use crate::helpers::*;
use crate::ids::ROOT_KIN_ALLY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Root-Kin Ally: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Tap two untapped creatures you control: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOT_KIN_ALLY,
        "Root-Kin Ally",
        "{4}{G}{G}",
        &["Elemental", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 2)],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Tap two untapped creatures you control: This creature gets +2/+2 until end of turn.",
        ),
    )
}
