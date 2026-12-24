use crate::ids::STRUGGLE_FOR_PROJECT_PURITY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Struggle for Project Purity: As this enchantment enters, choose Brotherhood or Enclave.
// • Brotherhood — At the beginning of your upkeep, each opponent draws a card. You draw a card for each card drawn this way.
// • Enclave — Whenever a player attacks you with one or more creatures, that player gets twice that many rad counters.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    let anchor = |word: usize, ability: Ability| {
        Ability::as_long_as(
            Condition::AnchorWordChosen(word),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    };
    CardDefinition::enchantment(STRUGGLE_FOR_PROJECT_PURITY, "Struggle for Project Purity", "{3}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(anchor(
            0,
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::EachOpponent,
                        count: Amount::Fixed(1),
                    }
                    .named("drawn"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("drawn"),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, each opponent draws a card. You draw a card for each card drawn this way."),
        ))
        .with_ability(anchor(
            1,
            Ability::triggered(
                // Rule 508.1b: declared as attacking you, not a planeswalker.
                Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(
                    ObjectFilter::creature().attacking_player(ControllerFilter::You),
                )),
                vec![],
                Effect::rad_counters(
                    PlayerRef::Triggering,
                    Amount::Scaled(Box::new(Amount::EventAmount), 2),
                ),
            )
            .with_text("Whenever a player attacks you with one or more creatures, that player gets twice that many rad counters."),
        ))
}
