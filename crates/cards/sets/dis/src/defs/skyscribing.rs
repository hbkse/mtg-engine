use crate::helpers::*;
use crate::ids::SKYSCRIBING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Skyscribing: Each player draws X cards.
// Forecast — {2}{U}, Reveal this card from your hand: Each player draws a card. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    let each_draws = |count: Amount| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::DrawCards {
            player: PlayerRef::ThatPlayer,
            count,
        }),
    };
    CardDefinition::sorcery(SKYSCRIBING, "Skyscribing", "{X}{U}{U}")
        .spell(vec![], each_draws(Amount::X))
        .with_ability(Ability::forecast(
            vec![mana("{2}{U}")],
            vec![],
            each_draws(Amount::Fixed(1)),
            "Forecast — {2}{U}, Reveal this card from your hand: Each player draws a card. (Activate only during your upkeep and only once each turn.)",
        ))
}
