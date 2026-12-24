use crate::ids::U_S_S_PROMETHEUS_PROTOTYPE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// U.S.S. Prometheus, Prototype: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
// 4+ | Flying
// 8+ | Multivector Assault Mode — Whenever U.S.S. Prometheus deals combat damage to an opponent, it deals that much damage to each other opponent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(U_S_S_PROMETHEUS_PROTOTYPE, "U.S.S. Prometheus, Prototype", "{5}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(6, 6)

        .with_ability(Ability::station())
        .station_symbol(4, vec![Ability::Keyword(Keyword::Flying)], true)
        .station_symbol(
            8,
            vec![
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::attached_self(),
                        Some(true),
                        DamageRecipient::Player(Who::Opponent),
                    ),
                    vec![],
                    // Each opponent but the one dealt the damage (nobody in a
                    // two-player game).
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
                .with_text("Multivector Assault Mode — Whenever U.S.S. Prometheus deals combat damage to an opponent, it deals that much damage to each other opponent."),
            ],
            false,
        )
}
