use crate::helpers::*;
use crate::ids::SNUFF_OUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Snuff Out: If you control a Swamp, you may pay 4 life rather than pay this spell's mana cost.
// Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNUFF_OUT, "Snuff Out", "{3}{B}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Swamp"),
                1,
            )),
            additional: vec![Cost::PayLife(4)],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
}
