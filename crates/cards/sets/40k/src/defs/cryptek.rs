use crate::helpers::*;
use crate::ids::CRYPTEK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Cryptek: {1}{B}, {T}: Choose another target artifact creature you control. When that creature dies this turn, return it to the battlefield tapped under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPTEK, "Cryptek", "{3}{B}", &["Necron", "Wizard"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .with(Predicate::Type(vec![CardType::Artifact]))
                        .you_control()
                        .other(),
                )],
                // Rules 603.7b / 603.6c: a delayed trigger lasting this turn, which finds
                // the card in the graveyard.
                Effect::delayed(
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Target(0),
                        to_graveyard: true,
                        to_exile: false,
                        elsewhere: false,
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                )
                .this_turn(),
            )
            .with_text("{1}{B}, {T}: Choose another target artifact creature you control. When that creature dies this turn, return it to the battlefield tapped under your control."),
        )
}
