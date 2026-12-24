use crate::ids::EGO_ERASURE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ego Erasure: Changeling (This card is every creature type.)
// Creatures target player controls get -2/-0 and lose all creature types until end of turn.
pub fn card() -> CardDefinition {
    let theirs = || Objects::Matching(ObjectFilter::creature().controlled_by_target(0));
    CardDefinition::instant(EGO_ERASURE, "Ego Erasure", "{2}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shapeshifter"])
        .with_keywords(&[Keyword::Changeling])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Pump {
                    what: theirs(),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(0),
                },
                Effect::until_end_of_turn(
                    theirs(),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_creature_types: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
}
