use crate::ids::ARGOTHIAN_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Argothian Elder: {T}: Untap two target lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_ELDER,
        "Argothian Elder",
        "{3}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .different_from_target(0),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{T}: Untap two target lands."),
    )
}
