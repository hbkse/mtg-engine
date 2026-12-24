use crate::ids::BULLSEYE_DEATH_DEALER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bullseye, Death Dealer: When Bullseye enters, you may sacrifice an artifact or discard a nonland card. When you do, Bullseye deals 2 damage to any target.
// {3}, {T}, Sacrifice an artifact or discard a nonland card: Bullseye deals 2 damage to any target.
pub fn card() -> CardDefinition {
    let (artifact, nonland) = artifact_or_nonland_card();
    CardDefinition::creature(
        BULLSEYE_DEATH_DEALER,
        "Bullseye, Death Dealer",
        "{2}{B/R}",
        &["Human", "Assassin", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: artifact.clone(),
                    discard: nonland.clone(),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::any_target()],
                    effect: Box::new(Effect::damage(2, 0)),
                })),
                otherwise: None,
            },
        )
        .with_text("When Bullseye enters, you may sacrifice an artifact or discard a nonland card. When you do, Bullseye deals 2 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{3}").unwrap()),
                Cost::Tap,
                Cost::SacrificeOrDiscard {
                    sacrifice: artifact,
                    discard: nonland,
                },
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{3}, {T}, Sacrifice an artifact or discard a nonland card: Bullseye deals 2 damage to any target."),
    )
}

/// "Sacrifice an artifact or discard a nonland card" (rules 701.21a,
/// 701.9a).
fn artifact_or_nonland_card() -> (ObjectFilter, ObjectFilter) {
    (
        ObjectFilter::permanent().with_type(CardType::Artifact),
        ObjectFilter::card_in_hand().not_type(CardType::Land),
    )
}
