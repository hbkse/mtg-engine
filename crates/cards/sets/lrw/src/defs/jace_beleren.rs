use crate::ids::JACE_BELEREN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Jace Beleren: +2: Each player draws a card.
// −1: Target player draws a card.
// −10: Target player mills twenty cards.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JACE_BELEREN, "Jace Beleren", "{1}{U}{U}", "Jace", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("+2: Each player draws a card."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("−1: Target player draws a card."),
        )
        .with_ability(
            Ability::loyalty(
                -10,
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(20),
                },
            )
            .with_text("−10: Target player mills twenty cards."),
        )
}
