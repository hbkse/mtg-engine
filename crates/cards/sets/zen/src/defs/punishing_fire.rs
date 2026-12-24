use crate::helpers::*;
use crate::ids::PUNISHING_FIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Punishing Fire: Punishing Fire deals 2 damage to any target.
// Whenever an opponent gains life, you may pay {R}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNISHING_FIRE, "Punishing Fire", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
        .with_ability(
            // Rule 113.6k: it works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::gains_life(Who::Opponent, false),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever an opponent gains life, you may pay {R}. If you do, return this card from your graveyard to your hand."),
        )
}
