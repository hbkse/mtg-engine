use crate::ids::SPLINTERS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Splinter's Technique: Sneak {1}{B} (You may cast this spell for {1}{B} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLINTERS_TECHNIQUE, "Splinter's Technique", "{3}{B}")
        .with_ability(Ability::sneak("{1}{B}"))
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" must find one if
                // the library has any.
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
}
