use crate::helpers::*;
use crate::ids::THE_MIRARI_CONJECTURE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Mirari Conjecture: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Return target instant card from your graveyard to your hand.
// II — Return target sorcery card from your graveyard to your hand.
// III — Until end of turn, whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_MIRARI_CONJECTURE, "The Mirari Conjecture", "{4}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Instant)
                        .you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("I — Return target instant card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Sorcery)
                        .you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("II — Return target sorcery card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        instant_or_sorcery_spell(),
                    ))),
                    vec![],
                    Effect::copy_spell(Objects::Triggering),
                ),
            )
            .with_text("III — Until end of turn, whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy."),
        )
}
