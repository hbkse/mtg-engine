use crate::ids::ULAMOG_THE_INFINITE_GYRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ulamog, the Infinite Gyre: When you cast this spell, destroy target permanent.
// Indestructible
// Annihilator 4 (Whenever this creature attacks, defending player sacrifices four permanents of their choice.)
// When Ulamog is put into a graveyard from anywhere, its owner shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULAMOG_THE_INFINITE_GYRE,
        "Ulamog, the Infinite Gyre",
        "{11}",
        &["Eldrazi"],
        10,
        10,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When you cast this spell, destroy target permanent."),
    )
    .with_keywords(&[Keyword::Indestructible])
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
        .with_text("When Ulamog is put into a graveyard from anywhere, its owner shuffles their graveyard into their library."),
    )
}
