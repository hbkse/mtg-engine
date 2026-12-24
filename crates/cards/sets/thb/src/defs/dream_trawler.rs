use crate::ids::DREAM_TRAWLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dream Trawler: Flying, lifelink
// Whenever you draw a card, this creature gets +1/+0 until end of turn.
// Whenever this creature attacks, draw a card.
// Discard a card: This creature gains hexproof until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_TRAWLER,
        "Dream Trawler",
        "{2}{W}{W}{U}{U}",
        &["Sphinx"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever you draw a card, this creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::draw(1))
            .with_text("Whenever this creature attacks, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Hexproof),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Discard a card: This creature gains hexproof until end of turn. Tap it."),
    )
}
