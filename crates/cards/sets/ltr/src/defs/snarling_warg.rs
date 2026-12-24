use crate::helpers::*;
use crate::ids::SNARLING_WARG;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Snarling Warg: Menace (This creature can't be blocked except by two or more creatures.)
// As long as you control a Goblin or Orc, this creature gets +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNARLING_WARG, "Snarling Warg", "{3}{B}", &["Wolf"], 3, 4)
        .with_keywords(&[Keyword::Menace])
        .with_ability(self_static(
            control_at_least(
                ObjectFilter::permanent().subtype("Goblin").subtype("Orc"),
                1,
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
}
