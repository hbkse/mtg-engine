use crate::ids::SKYSHROUD_ARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skyshroud Archer: {T}: Target creature with flying gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_ARCHER,
        "Skyshroud Archer",
        "{G}",
        &["Elf", "Archer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::pump(Objects::Target(0), -1, -1),
        )
        .with_text("{T}: Target creature with flying gets -1/-1 until end of turn."),
    )
}
