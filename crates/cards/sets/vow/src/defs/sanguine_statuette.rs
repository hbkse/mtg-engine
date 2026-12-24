use crate::helpers::*;
use crate::ids::SANGUINE_STATUETTE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Sanguine Statuette: When this artifact enters, create a Blood token.
// Whenever you sacrifice a Blood token, you may have this artifact become a 3/3 Vampire artifact creature with haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SANGUINE_STATUETTE, "Sanguine Statuette", "{1}{R}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("vow", token_ids::BLOOD), 1)).with_text("When this artifact enters, create a Blood token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().you_control().token(true).subtype("Blood")),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            // Rule 205.1b: any other creature types are replaced.
                            set_subtypes: Some(vec!["Vampire".into()]),
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("Whenever you sacrifice a Blood token, you may have this artifact become a 3/3 Vampire artifact creature with haste until end of turn."),
        )
}
