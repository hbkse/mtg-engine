use crate::helpers::*;
use crate::ids::EMBER_EYE_WOLF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ember-Eye Wolf: Haste
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBER_EYE_WOLF, "Ember-Eye Wolf", "{1}{R}", &["Wolf"], 1, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
                .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
        )
}
