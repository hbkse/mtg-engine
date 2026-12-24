use crate::helpers::*;
use crate::ids::LEVITATING_STATUE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Levitating Statue: Flying
// Whenever you cast a noncreature spell, put a +1/+1 counter on this artifact.
// {2}: This artifact becomes a 1/1 Construct artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEVITATING_STATUE, "Levitating Statue", "{2}")
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text(
                "Whenever you cast a noncreature spell, put a +1/+1 counter on this artifact.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(strings(&["Construct"])),
                        set_base_pt: Some((1, 1)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text(
                "{2}: This artifact becomes a 1/1 Construct artifact creature until end of turn.",
            ),
        )
}
