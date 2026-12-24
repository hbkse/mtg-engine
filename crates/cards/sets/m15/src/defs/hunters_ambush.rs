use crate::ids::HUNTERS_AMBUSH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hunter's Ambush: Prevent all combat damage that would be dealt by nongreen creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNTERS_AMBUSH, "Hunter's Ambush", "{2}{G}").spell(
        vec![],
        // Rules 615.1a, 611.2c: a prevention effect for the rest of the
        // turn, covering creatures that arrive later too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().not_color(Color::Green)),
            amount: Default::default(),
            then: None,
        })]),
    )
}
