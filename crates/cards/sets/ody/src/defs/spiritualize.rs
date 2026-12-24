use crate::ids::SPIRITUALIZE;
use mtg_engine_core::ability::{DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Spiritualize: Until end of turn, whenever target creature deals damage, you gain that much life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIRITUALIZE, "Spiritualize", "{2}{W}")
        // "Target creature" is fixed as the delayed trigger is created.
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                        ObjectFilter::creature().with(Predicate::IsTarget(0)),
                        None,
                        DamageRecipient::Anything,
                    ))),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::EventAmount,
                    },
                ),
                Effect::draw(1),
            ]),
        )
}
