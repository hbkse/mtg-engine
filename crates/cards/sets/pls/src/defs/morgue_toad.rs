use crate::helpers::*;
use crate::ids::MORGUE_TOAD;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Morgue Toad: Sacrifice this creature: Add {U}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORGUE_TOAD, "Morgue Toad", "{2}{B}", &["Frog"], 2, 2).with_ability(
        mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Blue, Red])),
        ),
    )
}
