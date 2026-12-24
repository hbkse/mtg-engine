use crate::ids::ETHERSWORN_CANONIST;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ethersworn Canonist: Each player who has cast a nonartifact spell this turn can't cast additional nonartifact spells.
pub fn card() -> CardDefinition {
    let nonartifact = || ObjectFilter::spell().not_type(CardType::Artifact);
    CardDefinition::creature(
        ETHERSWORN_CANONIST,
        "Ethersworn Canonist",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::CantCast {
        // Rules 601.2i / 101.2: a second or later nonartifact spell.
        spells: nonartifact().nth_or_later_among_spells_this_turn(2, nonartifact()),
        casters: Who::Any,
    }))
}
