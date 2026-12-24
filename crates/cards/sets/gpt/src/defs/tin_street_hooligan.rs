use crate::helpers::*;
use crate::ids::TIN_STREET_HOOLIGAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tin Street Hooligan: When this creature enters, if {G} was spent to cast it, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIN_STREET_HOOLIGAN,
        "Tin Street Hooligan",
        "{1}{R}",
        &["Goblin", "Rogue"],
        2,
        1,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::Green),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, if {G} was spent to cast it, destroy target artifact.",
        ),
    )
}
