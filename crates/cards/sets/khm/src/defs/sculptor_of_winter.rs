use crate::ids::SCULPTOR_OF_WINTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sculptor of Winter: {T}: Untap target snow land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCULPTOR_OF_WINTER,
        "Sculptor of Winter",
        "{1}{G}",
        &["Elf", "Rogue"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Snow),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target snow land."),
    )
}
