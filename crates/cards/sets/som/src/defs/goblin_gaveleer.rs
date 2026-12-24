use crate::helpers::*;
use crate::ids::GOBLIN_GAVELEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Gaveleer: Trample
// This creature gets +2/+0 for each Equipment attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_GAVELEER,
        "Goblin Gaveleer",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(
            Box::new(count(ObjectFilter::permanent().subtype("Equipment").with(
                Predicate::AttachedTo(Box::new(ObjectFilter::attached_self())),
            ))),
            2,
        ),
        toughness: Amount::Fixed(0),
    }))
}
