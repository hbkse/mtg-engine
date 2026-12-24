use crate::ids::MARAUDING_BRINEFANG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Marauding Brinefang: Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARAUDING_BRINEFANG,
        "Marauding Brinefang",
        "{5}{U}{U}",
        &["Dinosaur"],
        6,
        7,
    )
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(Ability::typecycling("Island", "{2}"))
}
