use crate::ids::SWAY_OF_THE_STARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Sway of the Stars: Each player shuffles their hand, graveyard, and all permanents they own into their library, then draws seven cards. Each player's life total becomes 7.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWAY_OF_THE_STARS, "Sway of the Stars", "{8}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand(),
                    ObjectFilter::card_in_graveyard(),
                    ObjectFilter::permanent(),
                ])),
                position: LibraryPosition::Shuffled,
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
            // Rule 119.5: by gaining or losing the difference.
            Effect::SetLifeTotal {
                player: PlayerRef::EachPlayer,
                amount: Amount::Fixed(7),
            },
        ]),
    )
}
