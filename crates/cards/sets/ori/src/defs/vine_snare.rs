use crate::ids::VINE_SNARE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vine Snare: Prevent all combat damage that would be dealt this turn by creatures with power 4 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VINE_SNARE, "Vine Snare", "{2}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, covering creatures that arrive later too; each creature's
        // power is checked as the damage would be dealt.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().max_power(4)),
            amount: Default::default(),
            then: None,
        })]),
    )
}
