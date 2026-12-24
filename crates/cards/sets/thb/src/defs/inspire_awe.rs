use crate::helpers::*;
use crate::ids::INSPIRE_AWE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Inspire Awe: Prevent all combat damage that would be dealt this turn except combat damage that would be dealt by enchanted creatures and enchantment creatures. Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRE_AWE, "Inspire Awe", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature().except(enchanted_or_enchantment_creature())),
                amount: Default::default(),
                then: None,
            })]),
            Effect::scry(2),
        ]),
    )
}
