use crate::helpers::*;
use crate::ids::SPURRED_WOLVERINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spurred Wolverine: Tap two untapped Beasts you control: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPURRED_WOLVERINE,
        "Spurred Wolverine",
        "{4}{R}",
        &["Wolverine", "Beast"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Beast").you_control(), 2)],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("Tap two untapped Beasts you control: Target creature gains first strike until end of turn."),
    )
}
