use crate::helpers::*;
use crate::ids::AURIOK_WINDWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Auriok Windwalker: Flying
// {T}: Attach target Equipment you control to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_WINDWALKER,
        "Auriok Windwalker",
        "{3}{W}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control()),
                TargetSpec::object(creatures_you_control()).separate_word(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
        )
        .with_text("{T}: Attach target Equipment you control to target creature you control."),
    )
}
