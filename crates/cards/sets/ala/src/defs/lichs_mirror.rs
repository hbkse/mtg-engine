use crate::ids::LICHS_MIRROR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lich's Mirror: If you would lose the game, instead shuffle your hand, your graveyard, and all permanents you own into your library, then draw seven cards and your life total becomes 20.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LICHS_MIRROR, "Lich's Mirror", "{5}").with_ability(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::LoseGame { who: Who::You },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_hand().you_own(),
                        ObjectFilter::card_in_graveyard().you_own(),
                        ObjectFilter::permanent().you_own(),
                    ])),
                    position: LibraryPosition::Shuffled,
                },
                Effect::draw(7),
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(20),
                },
            ]))),
        },
    ))
}
