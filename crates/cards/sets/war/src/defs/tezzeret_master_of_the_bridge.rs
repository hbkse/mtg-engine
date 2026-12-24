use crate::ids::TEZZERET_MASTER_OF_THE_BRIDGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tezzeret, Master of the Bridge: Creature and planeswalker spells you cast have affinity for artifacts. (They cost {1} less to cast for each artifact you control.) +2: Tezzeret deals X damage to each opponent, where X is the number of artifacts you control. You gain X life. −3: Return target artifact card from your graveyard to your hand. −8: Exile the top ten cards of your library. Put all artifact cards from among them onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEZZERET_MASTER_OF_THE_BRIDGE,
        "Tezzeret, Master of the Bridge",
        "{4}{U}{B}",
        "Tezzeret",
        5,
    )
    .legendary()
    // Rule 610.5: each such spell gains affinity as it's cast.
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
        ability: Box::new(Ability::Affinity(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    }))
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: artifacts_you_control(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: artifacts_you_control(),
                },
            ]),
        )
        .with_text("+2: Tezzeret deals X damage to each opponent, where X is the number of artifacts you control. You gain X life."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−3: Return target artifact card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(10)),
                }).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Artifact)
                            .among(Objects::named("exiled")),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("−8: Exile the top ten cards of your library. Put all artifact cards from among them onto the battlefield."),
    )
}

fn artifacts_you_control() -> Amount {
    Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ),
        what: Aggregate::Count,
    }
}
