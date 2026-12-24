use crate::ids::WINGS_OF_VELIS_VEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Wings of Velis Vel: Changeling (This card is every creature type.)
// Until end of turn, target creature has base power and toughness 4/4, gains all creature types, and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WINGS_OF_VELIS_VEL, "Wings of Velis Vel", "{1}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(4),
                    Amount::Fixed(4),
                    true,
                ),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        all_creature_types: true,
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
}
