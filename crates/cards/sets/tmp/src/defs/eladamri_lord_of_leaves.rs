use crate::ids::ELADAMRI_LORD_OF_LEAVES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Eladamri, Lord of Leaves: Other Elf creatures have forestwalk. (They can't be blocked as long as defending player controls a Forest.)
// Other Elves have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELADAMRI_LORD_OF_LEAVES,
        "Eladamri, Lord of Leaves",
        "{G}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Elf").other(),
        Keyword::Forestwalk,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Elf").other(),
        Keyword::Shroud,
    ))
}
