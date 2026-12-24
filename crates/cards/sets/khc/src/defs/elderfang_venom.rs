use crate::helpers::*;
use crate::ids::ELDERFANG_VENOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elderfang Venom: Attacking Elves you control have deathtouch.
// Whenever an Elf you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    let elves = || ObjectFilter::permanent().subtype("Elf").you_control();
    CardDefinition::enchantment(ELDERFANG_VENOM, "Elderfang Venom", "{2}{B}{G}")
        .with_ability(Ability::grant(elves().attacking(), Keyword::Deathtouch))
        .with_ability(
            Ability::triggered(Trigger::dies(elves()), vec![], drain(1)).with_text(
                "Whenever an Elf you control dies, each opponent loses 1 life and you gain 1 life.",
            ),
        )
}
