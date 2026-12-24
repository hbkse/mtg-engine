use crate::ids::PHYREXIAN_ESPIONAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Phyrexian Espionage: Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
// Draw two cards. If this spell was kicked, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHYREXIAN_ESPIONAGE, "Phyrexian Espionage", "{2}{U}")
        .with_ability(Ability::kicker("{1}{B}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::when(
                    Condition::Kicked,
                    Effect::Discard {
                        player: PlayerRef::EachOpponent,
                        count: Some(1.into()),
                    },
                ),
            ]),
        )
}
