use crate::helpers::*;
use crate::ids::CONCILIATORS_DUELIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Conciliator's Duelist: When this creature enters, draw a card. Each player loses 1 life.
// Repartee — Whenever you cast an instant or sorcery spell that targets a creature, exile up to one target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONCILIATORS_DUELIST, "Conciliator's Duelist", "{W}{W}{B}{B}", &["Kor", "Warlock"], 4, 3)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::EachPlayer,
                    amount: Amount::Fixed(1),
                },
            ]))
            .with_text("When this creature enters, draw a card. Each player loses 1 life."),
        )
        .with_ability(
            Ability::triggered(
                repartee(),
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // The exiled card follows the target, the spell and its caster
                    // (rule 603.7c).
                    Effect::Delayed {
                        at: DelayedAt::NextEndStep,
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }), targets: vec![], this_turn: false,
                    },
                ]),
            )
            .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, exile up to one target creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
