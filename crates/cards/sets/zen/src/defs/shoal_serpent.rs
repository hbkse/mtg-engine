use crate::helpers::*;
use crate::ids::SHOAL_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Shoal Serpent: Defender
// Landfall — Whenever a land you control enters, this creature loses defender until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHOAL_SERPENT, "Shoal Serpent", "{5}{U}", &["Serpent"], 5, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Defender],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, this creature loses defender until end of turn."),
        )
}
