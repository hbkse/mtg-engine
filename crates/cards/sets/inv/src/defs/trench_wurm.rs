use crate::helpers::*;
use crate::ids::TRENCH_WURM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trench Wurm: {2}{R}, {T}: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRENCH_WURM, "Trench Wurm", "{3}{B}", &["Wurm"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{R}, {T}: Destroy target nonbasic land."),
    )
}
