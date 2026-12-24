use crate::ids::SHINING_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shining Armor: Flash
// When this Equipment enters, attach it to target Knight you control.
// Equipped creature gets +0/+2 and has vigilance.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHINING_ARMOR, "Shining Armor", "{1}{W}", "{3}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Knight").you_control(),
                )],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target Knight you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
