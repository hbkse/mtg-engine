use crate::ids::FLEETWHEEL_CRUISER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Fleetwheel Cruiser: Trample, haste
// When this Vehicle enters, it becomes an artifact creature until end of turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLEETWHEEL_CRUISER, "Fleetwheel Cruiser", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 3)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::when_enters(Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            })
            .with_text(
                "When this Vehicle enters, it becomes an artifact creature until end of turn.",
            ),
        )
        .with_ability(Ability::crew(2))
}
