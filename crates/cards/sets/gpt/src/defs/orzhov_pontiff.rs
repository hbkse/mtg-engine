use crate::ids::ORZHOV_PONTIFF;
use mtg_engine_core::ability::{Ability, FunctionsIn, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Orzhov Pontiff: Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, choose one —
// • Creatures you control get +1/+1 until end of turn.
// • Creatures you don't control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    let text = "When this creature enters or the creature it haunts dies, choose one —";
    let modes = || {
        vec![
            (
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            ),
            (
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ),
        ]
    };
    // The same modal ability twice: on the battlefield for "enters", in exile
    // for "the creature it haunts dies" (rules 603.6a, 702.55c).
    let on_battlefield = Ability::triggered_modal(Trigger::this_enters(), None, modes(), false);
    let in_exile = match Ability::triggered_modal(
        Trigger::dies(ObjectFilter::in_zone(FilterZone::Any).haunted_by_source()),
        None,
        modes(),
        false,
    ) {
        Ability::Triggered(mut t) => {
            t.functions_in = FunctionsIn::Exile;
            Ability::Triggered(t)
        }
        other => other,
    };
    CardDefinition::creature(
        ORZHOV_PONTIFF,
        "Orzhov Pontiff",
        "{1}{W}{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::haunt())
    .with_ability(on_battlefield.with_text(text))
    .with_ability(in_exile.with_text(text))
}
