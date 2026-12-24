use crate::helpers::*;
use crate::ids::CHAOS_WARP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Chaos Warp: The owner of target permanent shuffles it into their library, then reveals the top card of their library. If it's a permanent card, they put it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAOS_WARP, "Chaos Warp", "{2}{R}").spell(
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::OwnerOfTarget(0),
                count: Box::new(Amount::Fixed(1)),
            })
            .named("revealed"),
            // One that can't enter (an Aura with nothing to enchant) stays
            // on top (303.4g).
            Effect::when(
                Condition::Matches {
                    what: Objects::named("revealed"),
                    filter: permanent_card(FilterZone::Any),
                },
                Effect::PutOntoBattlefield {
                    what: Objects::named("revealed"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ),
        ]),
    )
}
