use crate::ids::VIGOROUS_CHARGE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Vigorous Charge: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// Target creature gains trample until end of turn. Whenever that creature deals combat damage this turn, if this spell was kicked, you gain life equal to that damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIGOROUS_CHARGE, "Vigorous Charge", "{G}")
        .with_ability(Ability::kicker("{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::when(
                    Condition::Kicked,
                    // "That creature" is fixed as the delayed trigger is created
                    // (603.7c); one trigger for all the damage it deals at once.
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                            ObjectFilter::creature().with(Predicate::IsTarget(0)),
                            Some(true),
                            DamageRecipient::Anything,
                        ))),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::EventAmount,
                        },
                    ),
                ),
            ]),
        )
}
