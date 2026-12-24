use crate::helpers::*;
use crate::ids::LILIANA_DEATH_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Liliana, Death Mage: +1: Return up to one target creature card from your graveyard to your hand.
// −3: Destroy target creature. Its controller loses 2 life.
// −7: Target opponent loses 2 life for each creature card in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_DEATH_MAGE,
        "Liliana, Death Mage",
        "{4}{B}{B}",
        "Liliana",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("+1: Return up to one target creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                lose(2, PlayerRef::ControllerOfTarget(0)),
            ]),
        )
        .with_text("−3: Destroy target creature. Its controller loses 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(Creature)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )),
                    2,
                ),
            },
        )
        .with_text("−7: Target opponent loses 2 life for each creature card in their graveyard."),
    )
}
