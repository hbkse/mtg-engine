use crate::helpers::*;
use crate::ids::AMARANT_CORAL;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Keyword, Restriction, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Amarant Coral: Trample
// Amarant Coral attacks each combat if able.
// No Mercy — Whenever Amarant Coral deals combat damage to an opponent, it deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMARANT_CORAL, "Amarant Coral", "{2}{R}{G}", &["Human", "Monk"], 5, 4)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                // "Each other opponent": each one but the player dealt the
                // damage, so nobody in a two-player game.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Not(Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::Triggering,
                        ))),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::EventAmount,
                        },
                    )),
                },
            )
            .with_text("No Mercy — Whenever Amarant Coral deals combat damage to an opponent, it deals that much damage to each other opponent."),
        )
}
