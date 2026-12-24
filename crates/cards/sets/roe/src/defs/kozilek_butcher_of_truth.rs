use crate::ids::KOZILEK_BUTCHER_OF_TRUTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kozilek, Butcher of Truth: When you cast this spell, draw four cards.
// Annihilator 4 (Whenever this creature attacks, defending player sacrifices four permanents of their choice.)
// When Kozilek is put into a graveyard from anywhere, its owner shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEK_BUTCHER_OF_TRUTH,
        "Kozilek, Butcher of Truth",
        "{10}",
        &["Eldrazi"],
        12,
        12,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::draw(4),
        )
        .with_text("When you cast this spell, draw four cards."),
    )
    .with_ability(Ability::annihilator(4))
    .with_ability(
        // Rule 113.6k: it triggers from the graveyard, from whatever zone
        // the card came; its owner shuffles their graveyard (itself included).
        Ability::triggered_from_graveyard(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Any),
            None,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Controller,
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    position: LibraryPosition::Shuffled,
                }),
            },
        )
        .with_text("When Kozilek is put into a graveyard from anywhere, its owner shuffles their graveyard into their library."),
    )
}
