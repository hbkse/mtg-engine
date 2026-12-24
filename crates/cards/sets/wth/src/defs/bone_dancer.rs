use crate::helpers::*;
use crate::ids::BONE_DANCER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bone Dancer: Whenever this creature attacks and isn't blocked, you may put the top creature card of defending player's graveyard onto the battlefield under your control. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    let top = || {
        ObjectFilter::card_in_graveyard()
            .owned_by(ControllerFilter::DefendingPlayer)
            .with_type(CardType::Creature)
            .top_of_graveyard_among(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))
    };
    CardDefinition::creature(BONE_DANCER, "Bone Dancer", "{1}{B}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
                vec![],
                Effect::when(
                    one_exists(top()),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::put_onto_battlefield(Objects::Matching(top())),
                            Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                        ])),
                    },
                ),
            )
            .with_text("Whenever this creature attacks and isn't blocked, you may put the top creature card of defending player's graveyard onto the battlefield under your control. If you do, this creature assigns no combat damage this turn."),
        )
}
