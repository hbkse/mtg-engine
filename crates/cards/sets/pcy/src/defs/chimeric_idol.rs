use crate::helpers::*;
use crate::ids::CHIMERIC_IDOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Chimeric Idol: {0}: Tap all lands you control. This artifact becomes a 3/3 Turtle artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHIMERIC_IDOL, "Chimeric Idol", "{3}").with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Turtle".into()]),
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{0}: Tap all lands you control. This artifact becomes a 3/3 Turtle artifact creature until end of turn."),
    )
}
