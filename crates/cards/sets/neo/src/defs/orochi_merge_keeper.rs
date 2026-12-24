use crate::helpers::*;
use crate::ids::OROCHI_MERGE_KEEPER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Orochi Merge-Keeper: {T}: Add {G}.
// As long as this creature is modified, it has "{T}: Add {G}{G}." (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROCHI_MERGE_KEEPER,
        "Orochi Merge-Keeper",
        "{1}{G}",
        &["Snake", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().modified(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
            )),
        },
    ))
}
