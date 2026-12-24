use crate::helpers::*;
use crate::ids::MYSTICAL_TETHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystical Tether: You may cast this spell as though it had flash if you pay {2} more to cast it.
// When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MYSTICAL_TETHER, "Mystical Tether", "{2}{W}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield."),
        )
}
