use crate::helpers::*;
use crate::ids::LEGION_VANGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Legion Vanguard: {1}, Sacrifice another creature: This creature explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEGION_VANGUARD,
        "Legion Vanguard",
        "{1}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().you_control().other()),
            ],
            vec![],
            Effect::explore(),
        )
        .with_text("{1}, Sacrifice another creature: This creature explores."),
    )
}
