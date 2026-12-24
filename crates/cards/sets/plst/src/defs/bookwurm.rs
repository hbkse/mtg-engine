use crate::helpers::*;
use crate::ids::BOOKWURM;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Bookwurm: Trample
// When this creature enters, you gain 3 life and draw a card.
// {2}{G}: Put this card from your graveyard into your library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOOKWURM, "Bookwurm", "{7}{G}", &["Wurm"], 7, 7)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]))
                .with_text("When this creature enters, you gain 3 life and draw a card."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{2}{G}")],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::NthFromTop(3),
            },
            None,
            "{2}{G}: Put this card from your graveyard into your library third from the top.",
        ))
}
