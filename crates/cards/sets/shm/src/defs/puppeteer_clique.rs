use crate::helpers::*;
use crate::ids::PUPPETEER_CLIQUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Puppeteer Clique: Flying
// When this creature enters, put target creature card from an opponent's graveyard onto the battlefield under your control. It gains haste. At the beginning of your next end step, exile it.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUPPETEER_CLIQUE,
        "Puppeteer Clique",
        "{3}{B}{B}",
        &["Faerie", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                // Rule 611.2a: no duration, so indefinitely.
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                // Rule 603.7c: the delayed trigger follows the creature.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                    Effect::exile(Objects::named("entered")),
                ),
            ]),
        )
        .with_text("When this creature enters, put target creature card from an opponent's graveyard onto the battlefield under your control. It gains haste. At the beginning of your next end step, exile it."),
    )
    .with_ability(Ability::persist())
}
