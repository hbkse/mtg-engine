use crate::ids::WORLDPURGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Worldpurge: Return all permanents to their owners' hands. Each player chooses up to seven cards in their hand, then shuffles the rest into their library. Each player loses all unspent mana.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORLDPURGE, "Worldpurge", "{4}{W/U}{W/U}{W/U}{W/U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent())),
            // Rule 608.2e: every player chooses first, then the rest are
            // shuffled in.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(7),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_hand()
                        .except(ObjectFilter::card_in_hand().among(Objects::named("chosen"))),
                ),
                position: LibraryPosition::Shuffled,
            },
            Effect::LoseUnspentMana(PlayerRef::EachPlayer),
        ]),
    )
}
