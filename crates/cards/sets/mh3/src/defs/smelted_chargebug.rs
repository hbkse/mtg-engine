use crate::ids::SMELTED_CHARGEBUG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smelted Chargebug: Menace
// When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gets +1/+0 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMELTED_CHARGEBUG,
        "Smelted Chargebug",
        "{1}{R}",
        &["Insect"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().other(),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::pump(0, 1, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gets +1/+0 and gains menace until end of turn."),
    )
}
