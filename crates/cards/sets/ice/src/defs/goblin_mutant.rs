use crate::helpers::*;
use crate::ids::GOBLIN_MUTANT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goblin Mutant: Trample
// This creature can't attack if defending player controls an untapped creature with power 3 or greater.
// This creature can't block creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MUTANT,
        "Goblin Mutant",
        "{2}{R}{R}",
        &["Goblin", "Mutant"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rule 508.1c: in a two-player game the defending player is the opponent.
        Ability::as_long_as(
            one_exists(
                ObjectFilter::creature()
                    .opponent_controls()
                    .tapped(false)
                    .min_power(3),
            ),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(3)),
    }))
}
