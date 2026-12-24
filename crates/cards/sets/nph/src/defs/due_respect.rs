use crate::ids::DUE_RESPECT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Due Respect: Permanents enter tapped this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUE_RESPECT, "Due Respect", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 614.1c / 611.2a: every player's permanents, from now on
            // this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::EntersTapped {
                filter: ObjectFilter::permanent(),
            })]),
            Effect::draw(1),
        ]),
    )
}
