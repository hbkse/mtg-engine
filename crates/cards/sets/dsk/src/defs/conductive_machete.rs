use crate::helpers::*;
use crate::ids::CONDUCTIVE_MACHETE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Conductive Machete: When this Equipment enters, manifest dread, then attach this Equipment to that creature. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// Equipped creature gets +2/+1.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CONDUCTIVE_MACHETE, "Conductive Machete", "{4}", "{4}")
        .with_ability(
            Ability::when_enters(manifest_dread_then_attach())
                .with_text("When this Equipment enters, manifest dread, then attach this Equipment to that creature."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
