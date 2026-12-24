use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

use crate::ids::CONSULATE_CRACKDOWN;

// Consulate Crackdown: When this enchantment enters, exile all artifacts your opponents control until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONSULATE_CRACKDOWN, "Consulate Crackdown", "{3}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Exile {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .opponent_controls(),
                    ),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile all artifacts your opponents control until this enchantment leaves the battlefield."),
        )
}
