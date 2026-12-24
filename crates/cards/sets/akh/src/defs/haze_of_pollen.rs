use crate::ids::HAZE_OF_POLLEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Haze of Pollen: Prevent all combat damage that would be dealt this turn.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAZE_OF_POLLEN, "Haze of Pollen", "{1}{G}")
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
        .with_ability(Ability::cycling("{3}"))
}
