use crate::ids::UNSTABLE_SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Unstable Shapeshifter: Whenever another creature enters, this creature becomes a copy of that creature, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSTABLE_SHAPESHIFTER,
        "Unstable Shapeshifter",
        "{3}{U}",
        &["Shapeshifter"],
        0,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Triggering,
                except: Default::default(),
                keep_this_ability: true,
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever another creature enters, this creature becomes a copy of that creature, except it has this ability."),
    )
}
