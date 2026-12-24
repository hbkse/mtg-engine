use crate::ids::RECKLESS_SCHOLAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Reckless Scholar: {T}: Target player draws a card, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_SCHOLAR,
        "Reckless Scholar",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            ]),
        )
        .with_text("{T}: Target player draws a card, then discards a card."),
    )
}
