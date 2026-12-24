use crate::helpers::*;
use crate::ids::SOLKANAR_THE_TAINTED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Sol'Kanar the Tainted: At the beginning of your end step, choose one that hasn't been chosen —
// • Draw a card.
// • Each opponent loses 2 life and you gain 2 life.
// • Sol'Kanar deals 3 damage to up to one other target creature or planeswalker.
// • Exile Sol'Kanar, then return it to the battlefield under an opponent's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLKANAR_THE_TAINTED,
        "Sol'Kanar the Tainted",
        "{2}{U}{B}{R}",
        &["Elemental", "Demon"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        // Rule 700.2: never a mode chosen for this object before; the
        // returned Sol'Kanar is a new object (400.7), so it starts over.
        Ability::triggered_modal(
            Trigger::step_begins(Step::End, Who::You),
            None,
            vec![
                (vec![], Effect::draw(1)),
                (vec![], drain(2)),
                (
                    vec![TargetSpec::creature_or_planeswalker().other().optional()],
                    Effect::damage(3, 0),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: Some(PlayerRef::EachOpponent),
                            attached_to: None,
                        },
                    ]),
                ),
            ],
            true,
        )
        .with_text("At the beginning of your end step, choose one that hasn't been chosen —\n• Draw a card.\n• Each opponent loses 2 life and you gain 2 life.\n• Sol'Kanar deals 3 damage to up to one other target creature or planeswalker.\n• Exile Sol'Kanar, then return it to the battlefield under an opponent's control."),
    )
}
