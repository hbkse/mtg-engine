use crate::ids::KULDOTHA_FLAMEFIEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kuldotha Flamefiend: When this creature enters, you may sacrifice an artifact. If you do, this creature deals 4 damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULDOTHA_FLAMEFIEND,
        "Kuldotha Flamefiend",
        "{4}{R}{R}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 601.2d: the division is announced as the trigger goes on
            // the stack.
            vec![TargetSpec::any_target().any_number().divided(4)],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                },
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature enters, you may sacrifice an artifact. If you do, this creature deals 4 damage divided as you choose among any number of targets."),
    )
}
