use crate::ids::GLIDER_STAFF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glider Staff: When this Equipment enters, airbend up to one target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Equipped creature gets +1/+1 and has flying.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLIDER_STAFF, "Glider Staff", "{2}{W}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::airbend(Objects::Target(0)),
            )
            .with_text("When this Equipment enters, airbend up to one target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::equip("{2}"))
}
