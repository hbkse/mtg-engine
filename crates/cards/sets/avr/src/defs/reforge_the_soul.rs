use crate::ids::REFORGE_THE_SOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Reforge the Soul: Each player discards their hand, then draws seven cards.
// Miracle {1}{R} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REFORGE_THE_SOUL, "Reforge the Soul", "{3}{R}{R}")
        .with_ability(Ability::miracle("{1}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ]),
        )
}
