use crate::ids::PAUSE_FOR_REFLECTION;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pause for Reflection: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PAUSE_FOR_REFLECTION, "Pause for Reflection", "{2}{G}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            // Rules 615.1a, 611.2c: a prevention effect for the rest of the
            // turn, covering creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        )
}
