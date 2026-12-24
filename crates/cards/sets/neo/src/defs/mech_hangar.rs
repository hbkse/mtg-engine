use crate::helpers::*;
use crate::ids::MECH_HANGAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mech Hangar: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Pilot or Vehicle spell.
// {3}, {T}: Target Vehicle becomes an artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(MECH_HANGAR, "Mech Hangar")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Pilot").subtype("Vehicle")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Vehicle"),
                )],
                becomes_artifact_creature(Objects::Target(0), true),
            )
            .with_text("{3}, {T}: Target Vehicle becomes an artifact creature until end of turn."),
        )
}
