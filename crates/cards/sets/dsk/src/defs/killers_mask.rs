use crate::helpers::*;
use crate::ids::KILLERS_MASK;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Killer's Mask: When this Equipment enters, manifest dread, then attach this Equipment to that creature. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// Equipped creature has menace.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KILLERS_MASK, "Killer's Mask", "{2}{B}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::when_enters(manifest_dread_then_attach())
                .with_text("When this Equipment enters, manifest dread, then attach this Equipment to that creature."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
        .with_ability(Ability::equip("{2}"))
}
