use crate::helpers::*;
use crate::ids::LEYLINE_OF_LIGHTNING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leyline of Lightning: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Whenever you cast a spell, you may pay {1}. If you do, this enchantment deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_LIGHTNING, "Leyline of Lightning", "{2}{R}{R}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(1),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast a spell, you may pay {1}. If you do, this enchantment deals 1 damage to target player or planeswalker."),
        )
}
