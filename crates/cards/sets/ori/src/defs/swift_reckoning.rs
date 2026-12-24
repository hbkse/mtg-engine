use crate::helpers::*;
use crate::ids::SWIFT_RECKONING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swift Reckoning: Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may cast this spell as though it had flash. (You may cast it any time you could cast an instant.)
// Destroy target tapped creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWIFT_RECKONING, "Swift Reckoning", "{1}{W}")
        // Spell mastery: cast as though it had flash (rule 601.3d).
        .with_ability(Ability::FlashIf(Condition::AmountAtLeast {
            amount: count(instant_or_sorcery_in_your_graveyard().other()),
            n: 2,
        }))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        )
}
