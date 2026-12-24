use crate::helpers::*;
use crate::ids::AETHER_SEARCHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};

// Aether Searcher: Reveal this card as you draft it. Reveal the next card you draft and note its name.
// When this creature enters, you may search your hand and/or library for a card with a name noted as you drafted cards named Aether Searcher. You may cast it without paying its mana cost. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Reveal this card as you draft it. Reveal the next card you
    // draft and note its name." never applied.
    CardDefinition::creature(
        AETHER_SEARCHER,
        "Aether Searcher",
        "{7}",
        &["Construct"],
        6,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
    .with_ability(
        Ability::when_enters(
            // No name was noted, so nothing is found and there is nothing to cast;
            // the hand and library may still be searched.
            may(Effect::search_and_or(
                vec![
                    CardSource::HandOf(PlayerRef::Controller),
                    CardSource::Library,
                ],
                |from| Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from,
                    filter: no_card_noted(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )),
        )
        .with_text("When this creature enters, you may search your hand and/or library for a card with a name noted as you drafted cards named Aether Searcher. You may cast it without paying its mana cost. If you search your library this way, shuffle."),
    )
}
