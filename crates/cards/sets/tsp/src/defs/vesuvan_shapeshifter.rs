use crate::ids::VESUVAN_SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vesuvan Shapeshifter: As this creature enters or is turned face up, you may choose another creature on the battlefield. If you do, until this creature is turned face down, it becomes a copy of that creature, except it has "At the beginning of your upkeep, you may turn this creature face down."
// Morph {1}{U}
pub fn card() -> CardDefinition {
    // Rule 707.9a: the ability the copy gains.
    let flip_down = Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::TurnFaceDown(Objects::This)),
        },
    )
    .with_text("At the beginning of your upkeep, you may turn this creature face down.");
    CardDefinition::creature(
        VESUVAN_SHAPESHIFTER,
        "Vesuvan Shapeshifter",
        "{3}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    // Rules 707.5 / 708.11 / 611.2b: chosen as it enters and each time it's
    // turned face up; the copy lasts until it's turned face down.
    .with_ability(Ability::Static(
        StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature().other(),
            except: CopyExceptions {
                add_abilities: vec![flip_down],
                until_turned_face_down: true,
                ..Default::default()
            },
            then: None,
        }
        .or_as_turned_face_up(),
    ))
    .with_ability(Ability::morph("{1}{U}"))
}
