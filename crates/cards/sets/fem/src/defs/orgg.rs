use crate::helpers::*;
use crate::ids::ORGG;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Orgg: Trample
// This creature can't attack if defending player controls an untapped creature with power 3 or greater.
// This creature can't block creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORGG, "Orgg", "{3}{R}{R}", &["Orgg"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        // Rule 508.1c: in a two-player game the defending player is the
        // opponent.
        .with_ability(Ability::as_long_as(
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(one_exists(
                    ObjectFilter::creature()
                        .controlled_by_that_player()
                        .tapped(false)
                        .min_power(3),
                )),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(3)),
        }))
}
