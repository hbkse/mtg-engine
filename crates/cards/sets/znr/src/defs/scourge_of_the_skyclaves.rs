use crate::ids::SCOURGE_OF_THE_SKYCLAVES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Scourge of the Skyclaves: Kicker {4}{B}
// When you cast this spell, if it was kicked, each player loses half their life, rounded up.
// Scourge of the Skyclaves's power and toughness are each equal to 20 minus the highest life total among players.
pub fn card() -> CardDefinition {
    let size = || {
        Amount::Minus(
            Box::new(Amount::Fixed(20)),
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachPlayer,
                amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
            }),
        )
    };
    CardDefinition::creature(
        SCOURGE_OF_THE_SKYCLAVES,
        "Scourge of the Skyclaves",
        "{1}{B}",
        &["Demon"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::kicker("{4}{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::Kicked,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        round_up: true,
                    },
                }),
            },
        )
        .with_text("When you cast this spell, if it was kicked, each player loses half their life, rounded up."),
    )
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: size(),
            toughness: size(),
        },
    ))
}
