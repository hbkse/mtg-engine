use crate::helpers::*;
use crate::ids::MISHRAS_FOUNDRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mishra's Foundry: {T}: Add {C}.
// {2}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a land.
// {1}, {T}: Target attacking Assembly-Worker gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISHRAS_FOUNDRY, "Mishra's Foundry")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Artifact, CardType::Creature],
                        add_subtypes: vec!["Assembly-Worker".into()],
                        set_base_pt: Some((2, 2)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}: This land becomes a 2/2 Assembly-Worker artifact creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Assembly-Worker")
                        .attacking(),
                )],
                Effect::pump(0, 2, 2),
            )
            .with_text("{1}, {T}: Target attacking Assembly-Worker gets +2/+2 until end of turn."),
        )
}
