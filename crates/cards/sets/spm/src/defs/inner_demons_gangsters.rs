use crate::ids::INNER_DEMONS_GANGSTERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Inner Demons Gangsters: Discard a card: This creature gets +1/+0 and gains menace until end of turn. Activate only as a sorcery. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNER_DEMONS_GANGSTERS,
        "Inner Demons Gangsters",
        "{3}{B}",
        &["Human", "Rogue", "Villain"],
        3,
        4,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("Discard a card: This creature gets +1/+0 and gains menace until end of turn. Activate only as a sorcery."),
    )
}
