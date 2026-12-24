use crate::helpers::*;
use crate::ids::POINTED_DISCUSSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Pointed Discussion: You draw two cards, lose 2 life, then create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POINTED_DISCUSSION, "Pointed Discussion", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
            create_blood(Amount::Fixed(1)),
        ]),
    )
}
