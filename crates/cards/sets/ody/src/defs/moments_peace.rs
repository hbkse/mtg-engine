use crate::ids::MOMENTS_PEACE;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Moment's Peace: Prevent all combat damage that would be dealt this turn.
// Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENTS_PEACE, "Moment's Peace", "{1}{G}")
        // Rules 615.1a, 611.2c: for the rest of the turn, creatures that arrive
        // later included.
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: PreventionAmount::All,
                then: None,
            })]),
        )
        .with_ability(Ability::flashback("{2}{G}"))
}
