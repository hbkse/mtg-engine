use crate::helpers::*;
use crate::ids::STEEL_PLUME_MARSHAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Steel-Plume Marshal: Flying
// Whenever this creature attacks, other attacking creatures you control with flying get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_PLUME_MARSHAL, "Steel-Plume Marshal", "{3}{W}{W}", &["Bird", "Soldier"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::Matching(
                    creatures_you_control()
                        .attacking()
                        .with_keyword(Keyword::Flying)
                        .other(),
                ),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            })
            .with_text("Whenever this creature attacks, other attacking creatures you control with flying get +2/+2 until end of turn."),
        )
}
