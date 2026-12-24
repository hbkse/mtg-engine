use crate::ids::FATHOM_SEER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fathom Seer: Morph—Return two Islands you control to their owner's hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FATHOM_SEER, "Fathom Seer", "{1}{U}", &["Illusion"], 1, 3)
        .with_ability(Ability::morph_with(vec![Cost::return_permanents(
            ObjectFilter::permanent().subtype("Island").you_control(),
            2,
        )]))
        .with_ability(
            Ability::triggered(Trigger::turned_face_up(), vec![], Effect::draw(2))
                .with_text("When this creature is turned face up, draw two cards."),
        )
}
