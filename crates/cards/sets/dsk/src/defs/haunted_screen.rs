use crate::helpers::*;
use crate::ids::HAUNTED_SCREEN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Haunted Screen: {T}: Add {W} or {B}.
// {T}, Pay 1 life: Add {G}, {U}, or {R}.
// {7}: Put seven +1/+1 counters on this artifact. It becomes a 0/0 Spirit creature in addition to its other types. Activate only once.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HAUNTED_SCREEN, "Haunted Screen", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Black]))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Green, ManaType::Blue, ManaType::Red],
                count: 1,
            }),
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                once_ever: true,
                ..ActivatedAbility::new(
                    vec![mana("{7}")],
                    vec![],
                    Effect::seq(vec![
                        Effect::Continuous {
                            what: Objects::This,
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_types: vec![CardType::Creature],
                                add_subtypes: strings(&["Spirit"]),
                                set_base_pt: Some((0, 0)),
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                        Effect::plus_one_counters_on_self(7),
                    ]),
                )
            })
            .with_text("{7}: Put seven +1/+1 counters on this artifact. It becomes a 0/0 Spirit creature in addition to its other types. Activate only once."),
        )
}
