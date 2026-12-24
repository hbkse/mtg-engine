use crate::helpers::*;
use crate::ids::DISSECTION_TOOLS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dissection Tools: When this Equipment enters, manifest dread, then attach this Equipment to that creature.
// Equipped creature gets +2/+2 and has deathtouch and lifelink.
// Equip—Sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DISSECTION_TOOLS, "Dissection Tools", "{5}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::when_enters(manifest_dread_then_attach())
                .with_text("When this Equipment enters, manifest dread, then attach this Equipment to that creature."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(Ability::equip_with(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            "Sacrifice a creature",
            false,
        ))
}
