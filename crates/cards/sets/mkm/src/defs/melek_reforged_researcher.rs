use crate::helpers::*;
use crate::ids::MELEK_REFORGED_RESEARCHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Melek, Reforged Researcher: Melek's power and toughness are each equal to twice the number of instant and sorcery cards in your graveyard.
// The first instant or sorcery spell you cast each turn costs {3} less to cast.
pub fn card() -> CardDefinition {
    let twice = || Amount::Scaled(Box::new(count(instant_or_sorcery_in_your_graveyard())), 2);
    CardDefinition::creature(
        MELEK_REFORGED_RESEARCHER,
        "Melek, Reforged Researcher",
        "{3}{U}{R}",
        &["Weird", "Detective"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: twice(),
            toughness: twice(),
        },
    ))
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().nth_among_spells_this_turn(1, instant_or_sorcery_spell()),
        amount: 3,
        per: None,
    }))
}
