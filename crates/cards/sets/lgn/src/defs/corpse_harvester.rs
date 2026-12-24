use crate::helpers::*;
use crate::ids::CORPSE_HARVESTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Corpse Harvester: {1}{B}, {T}, Sacrifice a creature: Search your library for a Zombie card and a Swamp card, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_HARVESTER,
        "Corpse Harvester",
        "{3}{B}{B}",
        &["Zombie", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::search_library_for_each(
                vec![library_card("Zombie"), library_card("Swamp")],
                CardDestination::Hand,
            ),
        )
        .with_text("{1}{B}, {T}, Sacrifice a creature: Search your library for a Zombie card and a Swamp card, reveal them, put them into your hand, then shuffle."),
    )
}
