use crate::ids::ELVISH_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elvish Champion: Other Elf creatures get +1/+1 and have forestwalk. (They can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    let other_elves = || ObjectFilter::creature().subtype("Elf").other();
    CardDefinition::creature(
        ELVISH_CHAMPION,
        "Elvish Champion",
        "{1}{G}{G}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(Ability::anthem(other_elves(), 1, 1))
    .with_ability(Ability::grant(other_elves(), Keyword::Forestwalk))
}
