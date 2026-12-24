use crate::helpers::*;
use crate::ids::OVER_THE_TOP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Over the Top: Each player reveals a number of cards from the top of their library equal to the number of nonland permanents they control, puts all permanent cards they revealed this way onto the battlefield, and puts the rest into their graveyard.
pub fn card() -> CardDefinition {
    // Each player's own count (rule 101.4: "that player" is bound per player).
    let n = || count(nonland_permanent().controlled_by_that_player());
    let revealed = |cards: ObjectFilter| cards.for_any_player().among(Objects::named("revealed"));
    CardDefinition::sorcery(OVER_THE_TOP, "Over the Top", "{5}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(n()),
                    })
                    .joining("revealed"),
                ),
            },
            // Rule 101.4: everyone's enter at the same time.
            Effect::performed_by(
                PlayerRef::EachPlayer,
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(revealed(permanent_card(FilterZone::Library))),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ),
            Effect::PutIntoGraveyard(Objects::Matching(revealed(ObjectFilter::in_zone(
                FilterZone::Library,
            )))),
        ]),
    )
}
