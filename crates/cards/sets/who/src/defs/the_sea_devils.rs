use crate::helpers::*;
use crate::ids::THE_SEA_DEVILS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Sea Devils: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create a 2/2 green Alien Salamander creature token with islandwalk. (It can't be blocked as long as defending player controls an Island.)
// III — Until end of turn, whenever a Salamander deals combat damage to a player, it deals that much damage to target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_SEA_DEVILS, "The Sea Devils", "{2}{G}")
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::create_tokens(token("who", token_ids::ALIEN_SALAMANDER), 1),
        )
        .with_text("I, II — Create a 2/2 green Alien Salamander creature token with islandwalk."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::delayed_targeting(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Salamander"),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                vec![TargetSpec::object(ObjectFilter::creature().triggering_player_controls())],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            ),
        )
        .with_text("III — Until end of turn, whenever a Salamander deals combat damage to a player, it deals that much damage to target creature that player controls."),
    )
}
