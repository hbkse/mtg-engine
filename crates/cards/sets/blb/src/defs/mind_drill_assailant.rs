use crate::helpers::*;
use crate::ids::MIND_DRILL_ASSAILANT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Mind Drill Assailant: Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+0.
// {2}{U/B}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIND_DRILL_ASSAILANT,
        "Mind Drill Assailant",
        "{2}{U/B}{U/B}",
        &["Rat", "Warlock"],
        2,
        5,
    )
    .with_ability(self_static(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{2}{U/B}")], vec![], Effect::surveil(1))
            .with_text("{2}{U/B}: Surveil 1."),
    )
}
