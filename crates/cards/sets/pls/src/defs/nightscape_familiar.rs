use crate::helpers::*;
use crate::ids::NIGHTSCAPE_FAMILIAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nightscape Familiar: Blue spells and red spells you cast cost {1} less to cast.
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSCAPE_FAMILIAR,
        "Nightscape Familiar",
        "{1}{B}",
        &["Zombie"],
        1,
        1,
    )
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().color(Color::Blue).color(Color::Red),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
}
