use crate::ids::RESTRICTED_OFFICE_LECTURE_HALL;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Restricted Office // Lecture Hall
// Restricted Office: When you unlock this door, destroy all creatures with power 3 or greater.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Lecture Hall: Other permanents you control have hexproof.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = RESTRICTED_OFFICE_LECTURE_HALL;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Restricted Office", "{2}{W}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_power(3))),
                )
                .with_text(
                    "When you unlock this door, destroy all creatures with power 3 or greater.",
                ),
            ),
        CardDefinition::enchantment(id, "Lecture Hall", "{5}{U}{U}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent().you_control().other(),
                ability: Box::new(Ability::Keyword(Hexproof)),
            })),
    )
}
