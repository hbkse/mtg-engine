use crate::ids::ANGELSONG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Angelsong: Prevent all combat damage that would be dealt this turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELSONG, "Angelsong", "{1}{W}")
        .spell(
            vec![],
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        )
        .with_ability(Ability::cycling("{2}"))
}
