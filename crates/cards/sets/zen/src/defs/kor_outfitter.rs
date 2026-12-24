use crate::ids::KOR_OUTFITTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kor Outfitter: When this creature enters, you may attach target Equipment you control to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_OUTFITTER,
        "Kor Outfitter",
        "{W}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control()),
                TargetSpec::creature().you_control().separate_word(),
            ],
            Effect::Optional {
                effect: Box::new(Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Target(1),
                }),
            },
        )
        .with_text("When this creature enters, you may attach target Equipment you control to target creature you control."),
    )
}
