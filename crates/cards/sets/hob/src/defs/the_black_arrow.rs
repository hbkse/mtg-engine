use crate::ids::THE_BLACK_ARROW;
use mtg_engine_core::ability::Keyword::{Flash, Reach};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Black Arrow: Flash
// When The Black Arrow enters, it deals 1 damage to any target. If a Dragon is dealt damage this way, destroy it.
// Equipped creature gets +1/+1 and has reach.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_BLACK_ARROW, "The Black Arrow", "{3}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::damage(1, 0).named("damaged"),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Dragon")
                            .among(Objects::named("damaged")),
                    )),
                ]),
            )
            .with_text("When The Black Arrow enters, it deals 1 damage to any target. If a Dragon is dealt damage this way, destroy it."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
        .with_ability(Ability::equip("{1}"))
}
