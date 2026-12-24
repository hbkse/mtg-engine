use crate::helpers::*;
use crate::ids::ROCKSTEADY_CRASH_COURSER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rocksteady, Crash Courser: Rocksteady can't be blocked by more than one creature.
// Boars you control can't be blocked by more than one creature.
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCKSTEADY_CRASH_COURSER,
        "Rocksteady, Crash Courser",
        "{4}{G}{G}",
        &["Rhino", "Mutant"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().subtype("Boar"),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
