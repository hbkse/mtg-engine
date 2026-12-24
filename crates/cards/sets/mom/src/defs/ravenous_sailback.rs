use crate::helpers::*;
use crate::ids::RAVENOUS_SAILBACK;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ravenous Sailback: When this creature enters, choose one —
// • This creature gains haste until end of turn.
// • Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_SAILBACK,
        "Ravenous Sailback",
        "{4}{G}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::gain_keyword(Objects::This, Haste)),
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• This creature gains haste until end of turn.\n• Destroy target artifact or enchantment."),
    )
}
