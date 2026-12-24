use crate::ids::SHIELDS_OF_VELIS_VEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shields of Velis Vel: Changeling (This card is every creature type.)
// Creatures target player controls get +0/+1 and gain all creature types until end of turn.
pub fn card() -> CardDefinition {
    let theirs = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    CardDefinition::instant(SHIELDS_OF_VELIS_VEL, "Shields of Velis Vel", "{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Pump {
                    what: theirs(),
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(1),
                },
                Effect::until_end_of_turn(
                    theirs(),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        all_creature_types: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
}
