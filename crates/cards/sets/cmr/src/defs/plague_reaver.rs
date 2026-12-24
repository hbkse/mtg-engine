use crate::helpers::*;
use crate::ids::PLAGUE_REAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Plague Reaver: At the beginning of your end step, sacrifice each other creature you control.
// Discard two cards, Sacrifice this creature: Choose target opponent. Return this creature to the battlefield under that player's control at the beginning of their next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUE_REAVER, "Plague Reaver", "{2}{B}", &["Beast"], 6, 5)
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::sacrifice(Objects::Matching(creatures_you_control().other())),
            )
            .with_text(
                "At the beginning of your end step, sacrifice each other creature you control.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard, Cost::DiscardCard, Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                // Rule 603.7: "this creature" is the card it became in the
                // graveyard (400.7), found only if it's still there.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                        Step::Upkeep,
                        PlayerRef::Target(0),
                    ))),
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Target(0)),
                        attached_to: None,
                    },
                ),
            )
            .with_text("Discard two cards, Sacrifice this creature: Choose target opponent. Return this creature to the battlefield under that player's control at the beginning of their next upkeep."),
        )
}
