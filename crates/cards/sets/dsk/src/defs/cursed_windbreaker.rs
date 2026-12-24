use crate::helpers::*;
use crate::ids::CURSED_WINDBREAKER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cursed Windbreaker: When this Equipment enters, manifest dread, then attach this Equipment to that creature.
// Equipped creature has flying.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CURSED_WINDBREAKER, "Cursed Windbreaker", "{2}{U}", "{3}")
        .with_ability(
            Ability::when_enters(manifest_dread_then_attach())
                .with_text("When this Equipment enters, manifest dread, then attach this Equipment to that creature."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
