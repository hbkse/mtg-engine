use crate::ids::ELVEN_RIDERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elven Riders: This creature can't be blocked except by Walls and/or creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVEN_RIDERS, "Elven Riders", "{3}{G}{G}", &["Elf"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            // Rule 509.1b: a restriction on which creatures may block it.
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature()
                    .not_subtype("Wall")
                    .without_keyword(Flying),
            ),
        }))
}
