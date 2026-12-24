use crate::helpers::*;
use crate::ids::KROSAN_GROUNDSHAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Krosan Groundshaker: {G}: Target Beast creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_GROUNDSHAKER,
        "Krosan Groundshaker",
        "{4}{G}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::object(creatures_of_type("Beast"))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{G}: Target Beast creature gains trample until end of turn."),
    )
}
