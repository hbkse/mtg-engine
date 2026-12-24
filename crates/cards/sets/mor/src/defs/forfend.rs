use crate::ids::FORFEND;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Forfend: Prevent all damage that would be dealt to creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORFEND, "Forfend", "{1}{W}").spell(
        vec![],
        // Rules 615.1a, 611.2c: for the rest of the turn, so creatures that
        // arrive later are covered too.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: None,
        })]),
    )
}
