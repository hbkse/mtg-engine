use crate::ids::ENIGMA_SPHINX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Enigma Sphinx: Flying
// When this creature is put into your graveyard from the battlefield, put it into your library third from the top.
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENIGMA_SPHINX, "Enigma Sphinx", "{4}{W}{U}{B}", &["Sphinx"], 5, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self().you_own()),
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::NthFromTop(3),
                },
            )
            .with_text("When this creature is put into your graveyard from the battlefield, put it into your library third from the top."),
        )
        .with_ability(Ability::cascade())
}
