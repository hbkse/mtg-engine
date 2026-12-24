use crate::ids::SCALDING_SALAMANDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Scalding Salamander: Whenever this creature attacks, you may have it deal 1 damage to each creature without flying defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALDING_SALAMANDER,
        "Scalding Salamander",
        "{2}{R}",
        &["Salamander"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(
                        ObjectFilter::creature()
                            .without_keyword(Keyword::Flying)
                            .controlled_by(ControllerFilter::DefendingPlayer),
                    ),
                    amount: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Whenever this creature attacks, you may have it deal 1 damage to each creature without flying defending player controls."),
    )
}
