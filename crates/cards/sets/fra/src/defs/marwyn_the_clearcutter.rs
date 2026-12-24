use crate::helpers::*;
use crate::ids::MARWYN_THE_CLEARCUTTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Marwyn, the Clearcutter: {2}, {T}, Sacrifice an artifact or land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARWYN_THE_CLEARCUTTER,
        "Marwyn, the Clearcutter",
        "{R}",
        &["Elf", "Warrior"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Land])
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, {T}, Sacrifice an artifact or land: Draw a card."),
    )
}
