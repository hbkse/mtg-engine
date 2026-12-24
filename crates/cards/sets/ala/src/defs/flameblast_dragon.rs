use crate::helpers::*;
use crate::ids::FLAMEBLAST_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Flameblast Dragon: Flying
// Whenever this creature attacks, you may pay {X}{R}. If you do, it deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAMEBLAST_DRAGON, "Flameblast Dragon", "{4}{R}{R}", &["Dragon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::any_target()],
                // Rule 107.3: X is chosen as the cost is paid.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{X}{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {X}{R}. If you do, it deals X damage to any target."),
        )
}
