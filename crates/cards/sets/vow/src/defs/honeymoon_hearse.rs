use crate::helpers::*;
use crate::ids::HONEYMOON_HEARSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Honeymoon Hearse: Trample
// Tap two untapped creatures you control: This Vehicle becomes an artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HONEYMOON_HEARSE, "Honeymoon Hearse", "{2}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control(), 2)],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("Tap two untapped creatures you control: This Vehicle becomes an artifact creature until end of turn."),
        )
}
