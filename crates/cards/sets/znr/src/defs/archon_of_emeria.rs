use crate::ids::ARCHON_OF_EMERIA;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Archon of Emeria: Flying
// Each player can't cast more than one spell each turn.
// Nonbasic lands your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_EMERIA,
        "Archon of Emeria",
        "{2}{W}",
        &["Archon"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    // Rules 601.2i / 101.2.
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
        casters: Who::Any,
    }))
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic)
            .opponent_controls(),
    }))
}
