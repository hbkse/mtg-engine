use crate::ids::GOLD_FORGED_THOPTERYX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Gold-Forged Thopteryx: Flying, lifelink
// Each legendary permanent you control has ward {2}. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLD_FORGED_THOPTERYX,
        "Gold-Forged Thopteryx",
        "{W}{U}",
        &["Dinosaur", "Thopter"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    // Rule 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .supertype(Supertype::Legendary)
            .you_control(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
}
