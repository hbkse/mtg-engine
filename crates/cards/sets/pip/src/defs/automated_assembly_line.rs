use crate::helpers::*;
use crate::ids::AUTOMATED_ASSEMBLY_LINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::Predicate;

// Automated Assembly Line: Whenever one or more artifact creatures you control deal combat damage to a player, you get {E} (an energy counter).
// Pay {E}{E}{E}: Create a tapped 3/3 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AUTOMATED_ASSEMBLY_LINE, "Automated Assembly Line", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])))
                        .with(EventPredicate::Combat(true))
                        .by(Who::Any),
                ),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever one or more artifact creatures you control deal combat damage to a player, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(3)],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("pip", token_ids::ROBOT_3_3_COLORLESS)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Pay {E}{E}{E}: Create a tapped 3/3 colorless Robot artifact creature token."),
        )
}
