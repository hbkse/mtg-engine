use crate::helpers::*;
use crate::ids::GOLBEZ_CRYSTAL_COLLECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Golbez, Crystal Collector: Whenever an artifact you control enters, surveil 1.
// At the beginning of your end step, if you control four or more artifacts, return target creature card from your graveyard to your hand. Then if you control eight or more artifacts, each opponent loses life equal to that card's power.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        GOLBEZ_CRYSTAL_COLLECTOR,
        "Golbez, Crystal Collector",
        "{U}{B}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifacts().you_control()),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever an artifact you control enters, surveil 1."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(artifacts(), 4),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                Effect::when(
                    control_at_least(artifacts(), 8),
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Quantity {
                            of: Objects::named("returned"),
                            what: Quantity::Power,
                        },
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your end step, if you control four or more artifacts, return target creature card from your graveyard to your hand. Then if you control eight or more artifacts, each opponent loses life equal to that card's power."),
    )
}
