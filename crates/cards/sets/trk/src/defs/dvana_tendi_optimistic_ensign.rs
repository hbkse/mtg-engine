use crate::helpers::*;
use crate::ids::DVANA_TENDI_OPTIMISTIC_ENSIGN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// D'Vana Tendi, Optimistic Ensign: {T}: Untap another target permanent.
// {3}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DVANA_TENDI_OPTIMISTIC_ENSIGN,
        "D'Vana Tendi, Optimistic Ensign",
        "{1}{G/U}{G/U}",
        &["Orion", "Scientist"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], Effect::surveil(1))
            .with_text("{3}: Surveil 1."),
    )
}
