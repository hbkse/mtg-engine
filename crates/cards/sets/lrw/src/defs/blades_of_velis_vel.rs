use crate::ids::BLADES_OF_VELIS_VEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Blades of Velis Vel: Changeling (This card is every creature type.)
// Up to two target creatures each get +2/+0 and gain all creature types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLADES_OF_VELIS_VEL, "Blades of Velis Vel", "{1}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![
                TargetSpec::creature().optional(),
                TargetSpec::creature().optional(),
            ],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        all_creature_types: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
}
