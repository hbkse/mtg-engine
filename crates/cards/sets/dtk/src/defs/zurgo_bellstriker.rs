use crate::ids::ZURGO_BELLSTRIKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Zurgo Bellstriker: Zurgo can't block creatures with power 2 or greater.
// Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZURGO_BELLSTRIKER,
        "Zurgo Bellstriker",
        "{R}",
        &["Orc", "Warrior"],
        2,
        2,
    )
    .legendary()
    // Rule 509.1b: a restriction on blocking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(2)),
    }))
    .dash("{1}{R}")
}
