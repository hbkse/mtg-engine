use crate::helpers::*;
use crate::ids::SEER_OF_THE_LAST_TOMORROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seer of the Last Tomorrow: {U}, {T}, Discard a card: Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEER_OF_THE_LAST_TOMORROW,
        "Seer of the Last Tomorrow",
        "{2}{U}",
        &["Snake", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{U}, {T}, Discard a card: Target player mills three cards."),
    )
}
