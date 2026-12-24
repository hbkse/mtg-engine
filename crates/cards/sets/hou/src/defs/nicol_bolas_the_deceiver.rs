use crate::helpers::*;
use crate::ids::NICOL_BOLAS_THE_DECEIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nicol Bolas, the Deceiver: +3: Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card.
// −3: Destroy target creature. Draw a card.
// −11: Nicol Bolas deals 7 damage to each opponent. You draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NICOL_BOLAS_THE_DECEIVER,
        "Nicol Bolas, the Deceiver",
        "{5}{U}{B}{R}",
        "Bolas",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            3,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::EachOpponent,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::EachOpponent))),
            },
        )
        .with_text("+3: Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
        )
        .with_text("−3: Destroy target creature. Draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -11,
            vec![],
            Effect::seq(vec![damage_each_opponent(7), Effect::draw(7)]),
        )
        .with_text("−11: Nicol Bolas deals 7 damage to each opponent. You draw seven cards."),
    )
}
