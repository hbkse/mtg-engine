use crate::helpers::*;
use crate::ids::STALKING_STONES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Stalking Stones: {T}: Add {C}.
// {6}: This land becomes a 3/3 Elemental artifact creature that's still a land. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::land(STALKING_STONES, "Stalking Stones")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{6}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text(
                "{6}: This land becomes a 3/3 Elemental artifact creature that's still a land.",
            ),
        )
}
