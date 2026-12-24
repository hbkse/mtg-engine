use crate::helpers::*;
use crate::ids::HOSTAGE_TAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hostage Taker: When this creature enters, exile another target creature or artifact until this creature leaves the battlefield. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOSTAGE_TAKER,
        "Hostage Taker",
        "{2}{U}{B}",
        &["Human", "Pirate"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().other())],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                }.named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("When this creature enters, exile another target creature or artifact until this creature leaves the battlefield. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell."),
    )
}
