use crate::helpers::*;
use crate::ids::DARETTI_INGENIOUS_ICONOCLAST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Daretti, Ingenious Iconoclast: +1: Create a 1/1 colorless Construct artifact creature token with defender.
// −1: You may sacrifice an artifact. If you do, destroy target artifact or creature.
// −6: Choose target artifact card in a graveyard or artifact on the battlefield. Create three tokens that are copies of it.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DARETTI_INGENIOUS_ICONOCLAST,
        "Daretti, Ingenious Iconoclast",
        "{1}{B}{R}",
        "Daretti",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(
                token("cn2", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT_DEFENDER),
                1,
            ),
        )
        .with_text("+1: Create a 1/1 colorless Construct artifact creature token with defender."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice { filter: artifact() },
                then: Some(Box::new(Effect::Destroy(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("−1: You may sacrifice an artifact. If you do, destroy target artifact or creature."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_graveyard().with_type(CardType::Artifact),
                    artifact(),
                ]),
            )],
            Effect::CreateTokenCopies {
                of: Objects::Target(0),
                count: Amount::Fixed(3),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                attached_to: None,
                tapped: false,
            },
        )
        .with_text("−6: Choose target artifact card in a graveyard or artifact on the battlefield. Create three tokens that are copies of it."),
    )
}
