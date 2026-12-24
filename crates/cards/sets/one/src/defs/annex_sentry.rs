use crate::helpers::*;
use crate::ids::ANNEX_SENTRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Annex Sentry: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature enters, exile target artifact or creature an opponent controls with mana value 3 or less until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANNEX_SENTRY,
        "Annex Sentry",
        "{2}{W}",
        &["Phyrexian", "Cleric"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::toxic(1))
    .with_ability(
        // Rule 610.3.
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                artifact_or_creature().opponent_controls().max_mana_value(3),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target artifact or creature an opponent controls with mana value 3 or less until this creature leaves the battlefield."),
    )
}
