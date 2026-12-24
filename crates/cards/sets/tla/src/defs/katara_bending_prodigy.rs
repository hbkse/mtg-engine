use crate::helpers::*;
use crate::ids::KATARA_BENDING_PRODIGY;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Katara, Bending Prodigy: At the beginning of your end step, if Katara is tapped, put a +1/+1 counter on her.
// Waterbend {6}: Draw a card. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_BENDING_PRODIGY,
        "Katara, Bending Prodigy",
        "{2}{U}",
        &["Human", "Warrior", "Ally"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and as it
        // resolves.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().tapped(true),
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "At the beginning of your end step, if Katara is tapped, put a +1/+1 counter on her.",
        ),
    )
    .with_ability(
        Ability::activated(vec![Cost::waterbend("{6}")], vec![], Effect::draw(1))
            .with_text("Waterbend {6}: Draw a card."),
    )
}
