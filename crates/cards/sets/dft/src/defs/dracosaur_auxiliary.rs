use crate::ids::DRACOSAUR_AUXILIARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dracosaur Auxiliary: Flying, haste
// Whenever this creature attacks while saddled, it deals 2 damage to any target.
// Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRACOSAUR_AUXILIARY,
        "Dracosaur Auxiliary",
        "{4}{R}{R}",
        &["Dinosaur", "Dragon", "Mount"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text(
            "Whenever this creature attacks while saddled, it deals 2 damage to any target.",
        ),
    )
    .with_ability(Ability::saddle(3))
}
