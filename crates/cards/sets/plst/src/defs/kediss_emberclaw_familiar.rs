use crate::ids::KEDISS_EMBERCLAW_FAMILIAR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kediss, Emberclaw Familiar: Whenever a commander you control deals combat damage to an opponent, it deals that much damage to each other opponent.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEDISS_EMBERCLAW_FAMILIAR,
        "Kediss, Emberclaw Familiar",
        "{1}{R}",
        &["Elemental", "Lizard"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().commander().you_control(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            // Rule 102.2: in a two-player game there's no other opponent.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::SamePlayer(
                        PlayerRef::ThatPlayer,
                        PlayerRef::Triggering,
                    ))),
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::EventAmount,
                    },
                )),
            },
        )
        .with_text("Whenever a commander you control deals combat damage to an opponent, it deals that much damage to each other opponent."),
    )
}
