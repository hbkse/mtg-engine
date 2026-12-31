use crate::helpers::*;
use crate::ids::DWYNEN_GILT_LEAF_DAEN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dwynen, Gilt-Leaf Daen: Reach. Other Elf creatures you control get +1/+1. Whenever Dwynen attacks, you gain 1 life for each attacking Elf you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWYNEN_GILT_LEAF_DAEN,
        "Dwynen, Gilt-Leaf Daen",
        "{2}{G}{G}",
        &["Elf", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Elf").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::when_attacks(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Elf")
                        .attacking(),
                ),
                what: Aggregate::Count,
            },
        })
        .with_text("Whenever Dwynen attacks, you gain 1 life for each attacking Elf you control."),
    )
}
