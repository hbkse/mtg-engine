use crate::helpers::*;
use crate::ids::EDEA_POSSESSED_SORCERESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Edea, Possessed Sorceress: Ward {2}
// At the beginning of combat on your turn, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.
// Whenever a creature you control but don't own dies, return it to the battlefield under its owner's control and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EDEA_POSSESSED_SORCERESS, "Edea, Possessed Sorceress", "{2}{U}{B}{R}", &["Human", "Warlock"], 2, 5)
        .legendary()
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("At the beginning of combat on your turn, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    creatures_you_control().with(!Predicate::Owner(ControllerFilter::You)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever a creature you control but don't own dies, return it to the battlefield under its owner's control and you draw a card."),
        )
}
