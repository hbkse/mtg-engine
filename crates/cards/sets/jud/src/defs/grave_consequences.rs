use crate::helpers::*;
use crate::ids::GRAVE_CONSEQUENCES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Grave Consequences: Each player may exile any number of cards from their graveyard. Then each player loses 1 life for each card in their graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer);
    CardDefinition::instant(GRAVE_CONSEQUENCES, "Grave Consequences", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each chooses in turn, then all are exiled at once.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: theirs(),
                    count: count(theirs()),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: count(theirs()),
                }),
            },
            Effect::draw(1),
        ]),
    )
}
