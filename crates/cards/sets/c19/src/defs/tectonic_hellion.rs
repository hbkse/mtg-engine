use crate::helpers::*;
use crate::ids::TECTONIC_HELLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tectonic Hellion: Haste
// Whenever this creature attacks, each player who controls the most lands sacrifices two lands of their choice.
pub fn card() -> CardDefinition {
    let their_lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .controlled_by(ControllerFilter::ThatPlayer),
        )
    };
    CardDefinition::creature(TECTONIC_HELLION, "Tectonic Hellion", "{5}{R}{R}", &["Hellion"], 8, 5)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 101.4: chosen in turn order, all sacrificed at once, so
            // who controls the most is judged before any land leaves.
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::IfElse {
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(their_lands()),
                            Box::new(Amount::GreatestForPlayers {
                                players: PlayerRef::EachPlayer,
                                amount: Box::new(their_lands()),
                            }),
                        ),
                        n: 0,
                    }),
                    then: Box::new(Amount::Fixed(2)),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
            },
        )
        .with_text("Whenever this creature attacks, each player who controls the most lands sacrifices two lands of their choice."),
    )
}
