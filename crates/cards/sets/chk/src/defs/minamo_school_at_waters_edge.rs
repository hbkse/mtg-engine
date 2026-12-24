use crate::helpers::*;
use crate::ids::MINAMO_SCHOOL_AT_WATERS_EDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Minamo, School at Water's Edge: {T}: Add {U}.
// {U}, {T}: Untap target legendary permanent.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        MINAMO_SCHOOL_AT_WATERS_EDGE,
        "Minamo, School at Water's Edge",
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(Blue))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().supertype(Supertype::Legendary),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{U}, {T}: Untap target legendary permanent."),
    )
}
