use crate::helpers::*;
use crate::ids::WATERBENDERS_RESTORATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Waterbender's Restoration: As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Exile X target creatures you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        WATERBENDERS_RESTORATION,
        "Waterbender's Restoration",
        "{U}{U}",
    )
    .with_subtypes(&["Lesson"])
    .with_ability(Ability::AdditionalCost(Cost::waterbend("{X}")))
    .spell(
        vec![TargetSpec::creature().you_control().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 603.7c: the exiled cards, fixed now.
            at_next_end_step(Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }),
        ]),
    )
}
