use crate::ids::SURVIVAL_CACHE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Survival Cache: You gain 2 life. Then if you have more life than an opponent, draw a card.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURVIVAL_CACHE, "Survival Cache", "{2}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                            ),
                            n: 1,
                        }),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
}
