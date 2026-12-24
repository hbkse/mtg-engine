use crate::ids::GRENZOS_RUFFIANS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Grenzo's Ruffians: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRENZOS_RUFFIANS,
        "Grenzo's Ruffians",
        "{2}{R}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(Ability::melee())
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOtherThanTriggering,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::SamePlayer(
                        PlayerRef::ThatPlayer,
                        PlayerRef::Controller,
                    ))),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: PlayerRef::ThatPlayer.into(),
                        amount: Amount::EventAmount,
                    },
                )),
            },
        )
        .with_text("Whenever this creature deals combat damage to an opponent, it deals that much damage to each other opponent."),
    )
}
