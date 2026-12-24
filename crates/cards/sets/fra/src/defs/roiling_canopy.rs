use crate::helpers::*;
use crate::ids::ROILING_CANOPY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roiling Canopy: This land enters tapped. Whenever a Forest you control enters, if you control at least five other Forests, target creature you control gets +3/+3 until end of turn. {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROILING_CANOPY, "Roiling Canopy")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(
                    ObjectFilter::permanent().subtype("Forest").you_control(),
                ),
                control_at_least(
                    ObjectFilter::permanent().subtype("Forest").other_than(Objects::Triggering),
                    5,
                ),
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 3, 3),
            )
            .with_text("Whenever a Forest you control enters, if you control at least five other Forests, target creature you control gets +3/+3 until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(Green))
}
