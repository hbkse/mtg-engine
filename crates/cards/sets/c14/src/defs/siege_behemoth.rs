use crate::helpers::*;
use crate::ids::SIEGE_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Siege Behemoth: Hexproof
// As long as this creature is attacking, for each creature you control, you may have that creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_BEHEMOTH,
        "Siege Behemoth",
        "{5}{G}{G}",
        &["Beast"],
        7,
        4,
    )
    .with_keywords(&[Keyword::Hexproof])
    // Rule 510.1c: decided for each creature as it assigns its damage.
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::as_though_unblocked(creatures_you_control()),
    ))
}
