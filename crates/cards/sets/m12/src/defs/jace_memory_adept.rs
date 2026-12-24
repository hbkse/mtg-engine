use crate::ids::JACE_MEMORY_ADEPT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Jace, Memory Adept: +1: Draw a card. Target player mills a card.
// 0: Target player mills ten cards.
// −7: Any number of target players each draw twenty cards.
pub fn card() -> CardDefinition {
    let mill = |n: i32| Effect::Mill {
        player: PlayerRef::Target(0),
        count: Amount::Fixed(n),
    };
    CardDefinition::planeswalker(
        JACE_MEMORY_ADEPT,
        "Jace, Memory Adept",
        "{3}{U}{U}",
        "Jace",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::player()],
            Effect::seq(vec![Effect::draw(1), mill(1)]),
        )
        .with_text("+1: Draw a card. Target player mills a card."),
    )
    .with_ability(
        Ability::loyalty(0, vec![TargetSpec::player()], mill(10))
            .with_text("0: Target player mills ten cards."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::player().any_number()],
            Effect::DrawCards {
                player: PlayerRef::EachTargetPlayer,
                count: Amount::Fixed(20),
            },
        )
        .with_text("−7: Any number of target players each draw twenty cards."),
    )
}
