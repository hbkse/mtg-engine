use crate::ids::DARETTI_ROCKETEER_ENGINEER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Daretti, Rocketeer Engineer: Daretti's power is equal to the greatest mana value among artifacts you control.
// Whenever Daretti enters or attacks, choose target artifact card in your graveyard. You may sacrifice an artifact. If you do, return the chosen card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARETTI_ROCKETEER_ENGINEER,
        "Daretti, Rocketeer Engineer",
        "{4}{R}",
        &["Goblin", "Artificer"],
        0,
        5,
    )
    .legendary()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                what: Aggregate::GreatestManaValue,
            },
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Graveyard)
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                },
                then: Some(Box::new(Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Daretti enters or attacks, choose target artifact card in your graveyard. You may sacrifice an artifact. If you do, return the chosen card to the battlefield."),
    )
}
