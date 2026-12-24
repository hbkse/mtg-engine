use crate::ids::TORPID_MOLOCH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Torpid Moloch: Defender (This creature can't attack.)
// Sacrifice three lands: This creature loses defender until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORPID_MOLOCH, "Torpid Moloch", "{R}", &["Lizard"], 3, 2)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![Cost::sacrifice_permanents(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    3,
                    vec![],
                )],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Defender],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Sacrifice three lands: This creature loses defender until end of turn."),
        )
}
