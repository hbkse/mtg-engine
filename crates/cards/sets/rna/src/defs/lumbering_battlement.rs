use crate::ids::LUMBERING_BATTLEMENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lumbering Battlement: Vigilance
// When this creature enters, exile any number of other nontoken creatures you control until it leaves the battlefield.
// This creature gets +2/+2 for each card exiled with it.
pub fn card() -> CardDefinition {
    let exiled = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::ExiledWithThis,
                what: Aggregate::Count,
            }),
            2,
        )
    };
    CardDefinition::creature(
        LUMBERING_BATTLEMENT,
        "Lumbering Battlement",
        "{4}{W}",
        &["Beast"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().you_control().other().token(false),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::Exile {
                what: Objects::named("chosen"),
                until_source_leaves: true,
            },
        ]))
        .with_text("When this creature enters, exile any number of other nontoken creatures you control until it leaves the battlefield."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: exiled(),
        toughness: exiled(),
    }))
}
