use crate::ids::NAMELESS_INVERSION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Nameless Inversion: Changeling (This card is every creature type.)
// Target creature gets +3/-3 and loses all creature types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NAMELESS_INVERSION, "Nameless Inversion", "{1}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, -3),
                // Rules 205.3m, 613.1d: layer 4.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_creature_types: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
}
