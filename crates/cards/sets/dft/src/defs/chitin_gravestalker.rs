use crate::ids::CHITIN_GRAVESTALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chitin Gravestalker: This spell costs {1} less to cast for each artifact and/or creature card in your graveyard.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITIN_GRAVESTALKER,
        "Chitin Gravestalker",
        "{5}{B}",
        &["Insect", "Warrior"],
        5,
        4,
    )
    // Rule 601.2f: a cost reduction applied as the spell is cast.
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(ObjectFilter::card_in_graveyard().you_control().any_type(&[
            mtg_engine_core::card::CardType::Artifact,
            mtg_engine_core::card::CardType::Creature,
        ])),
        condition: None,
    })
    .with_ability(Ability::cycling("{2}"))
}
