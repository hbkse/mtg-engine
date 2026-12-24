use crate::helpers::*;
use crate::ids::KILLER_INSTINCT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Killer Instinct: At the beginning of your upkeep, reveal the top card of your library. If it's a creature card, put it onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(KILLER_INSTINCT, "Killer Instinct", "{4}{R}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }.named("entered"),
                        Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                        // Rule 603.7c: the creature put onto the battlefield.
                        at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, reveal the top card of your library. If it's a creature card, put it onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step."),
    )
}
