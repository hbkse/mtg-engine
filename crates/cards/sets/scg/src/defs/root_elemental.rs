use crate::helpers::*;
use crate::ids::ROOT_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Root Elemental: Morph {5}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOT_ELEMENTAL,
        "Root Elemental",
        "{4}{G}{G}",
        &["Elemental"],
        6,
        5,
    )
    .with_ability(Ability::morph("{5}{G}{G}"))
    .with_ability(when_turned_face_up(
        vec![],
        may_put_from_hand(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
        "When this creature is turned face up, you may put a creature card from your hand onto the battlefield.",
    ))
}
