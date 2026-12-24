use crate::ids::STREAM_OF_THOUGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stream of Thought: Target player mills four cards. You shuffle up to four cards from your graveyard into your library.
// Replicate {2}{U}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STREAM_OF_THOUGHT, "Stream of Thought", "{U}")
        .with_ability(Ability::replicate("{2}{U}{U}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
                // Not targeted: chosen as it resolves, from what's in the
                // graveyard by then (rule 608.2d).
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().you_own(),
                    count: Amount::Fixed(4),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                // Rule 701.24d: the library is shuffled even with none chosen.
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .among(Objects::named("chosen")),
                    ),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
}
