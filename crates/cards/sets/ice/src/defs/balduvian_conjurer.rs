use crate::helpers::ice_age::snow_land;
use crate::ids::BALDUVIAN_CONJURER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Balduvian Conjurer: {T}: Target snow land becomes a 2/2 creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_CONJURER,
        "Balduvian Conjurer",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .with_ability(
        // Rule 205.1b: still a land.
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(snow_land())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((2, 2)),
                    ..Default::default()
                }),
            ),
        )
        .with_text(
            "{T}: Target snow land becomes a 2/2 creature until end of turn. It's still a land.",
        ),
    )
}
