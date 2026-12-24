use crate::helpers::*;
use crate::ids::AANG_SWIFT_SAVIOR_AANG_AND_LA_OCEANS_FURY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Aang, Swift Savior: Flash
// Flying
// When Aang enters, airbend up to one other target creature or spell. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Waterbend {8}: Transform Aang.
// // Aang and La, Ocean's Fury: Reach, trample
// Whenever Aang and La attack, put a +1/+1 counter on each tapped creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_SWIFT_SAVIOR_AANG_AND_LA_OCEANS_FURY,
        "Aang, Swift Savior",
        "{1}{W}{U}",
        &["Human", "Avatar", "Ally"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::creature().other()),
                TargetFilter::Object(ObjectFilter::spell()),
            ]))
            .optional()],
            Effect::airbend(Objects::Target(0)),
        )
        .with_text("When Aang enters, airbend up to one other target creature or spell. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{8}")],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Waterbend {8}: Transform Aang."),
    )
    .with_back_face(
        CardDefinition::creature(
            AANG_SWIFT_SAVIOR_AANG_AND_LA_OCEANS_FURY,
            "Aang and La, Ocean's Fury",
            "",
            &["Avatar", "Spirit", "Ally"],
            5,
            5,
        )
        .legendary()
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control().tapped(true))),
            )
            .with_text("Whenever Aang and La attack, put a +1/+1 counter on each tapped creature you control."),
        ),
    )
}
