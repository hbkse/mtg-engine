use crate::helpers::*;
use crate::ids::GUARDIAN_OF_THE_GATELESS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guardian of the Gateless: Flying
// This creature can block any number of creatures.
// Whenever this creature blocks, it gets +1/+1 until end of turn for each creature it's blocking.
pub fn card() -> CardDefinition {
    let blocking = count(ObjectFilter::creature().attacking().in_combat_with_source());
    CardDefinition::creature(
        GUARDIAN_OF_THE_GATELESS,
        "Guardian of the Gateless",
        "{4}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAnyNumber,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: blocking.clone(),
                toughness: blocking,
            },
        )
        .with_text("Whenever this creature blocks, it gets +1/+1 until end of turn for each creature it's blocking."),
    )
}
