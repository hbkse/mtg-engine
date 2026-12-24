use crate::helpers::*;
use crate::ids::PEACEWALKER_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Peacewalker Colossus: {1}{W}: Another target Vehicle you control becomes an artifact creature until end of turn.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PEACEWALKER_COLOSSUS, "Peacewalker Colossus", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Vehicle").you_control().other(),
                )],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}{W}: Another target Vehicle you control becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(4))
}
