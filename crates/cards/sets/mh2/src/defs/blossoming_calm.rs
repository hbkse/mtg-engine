use crate::ids::BLOSSOMING_CALM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blossoming Calm: You gain hexproof until your next turn. You gain 2 life.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOSSOMING_CALM, "Blossoming Calm", "{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof))),
                ]))),
                Effect::gain_life(2),
            ]),
        )
}
