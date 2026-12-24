use crate::ids::FRACTURED_SANITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Fractured Sanity: Each opponent mills fourteen cards.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// When you cycle this card, each opponent mills four cards.
pub fn card() -> CardDefinition {
    let mills = |n| Effect::Mill {
        player: PlayerRef::EachOpponent,
        count: Amount::Fixed(n),
    };
    CardDefinition::sorcery(FRACTURED_SANITY, "Fractured Sanity", "{U}{U}{U}")
        .spell(vec![], mills(14))
        .with_ability(Ability::cycling("{1}{U}"))
        .with_ability(
            Ability::triggered(Trigger::CycleThis, vec![], mills(4))
                .with_text("When you cycle this card, each opponent mills four cards."),
        )
}
