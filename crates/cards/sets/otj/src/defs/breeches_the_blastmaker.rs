use crate::ids::BREECHES_THE_BLASTMAKER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Breeches, the Blastmaker: Menace
// Whenever you cast your second spell each turn, you may sacrifice an artifact. If you do, flip a coin. When you win the flip, copy that spell. You may choose new targets for the copy. When you lose the flip, Breeches deals damage equal to that spell's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREECHES_THE_BLASTMAKER,
        "Breeches, the Blastmaker",
        "{1}{U}{R}",
        &["Goblin", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                },
                then: Some(Box::new(Effect::flip_coin(
                    Some(Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    }),
                    Some(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_target()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            },
                        }),
                    }),
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast your second spell each turn, you may sacrifice an artifact. If you do, flip a coin. When you win the flip, copy that spell. You may choose new targets for the copy. When you lose the flip, Breeches deals damage equal to that spell's mana value to any target."),
    )
}
