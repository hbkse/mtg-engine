use crate::ids::EXCAVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Excavator: {T}, Sacrifice a basic land: Target creature gains landwalk of each of the land types of the sacrificed land until end of turn. (It can't be blocked as long as defending player controls a land of any of those types.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXCAVATOR, "Excavator", "{2}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::creature()],
            // Rule 608.2h: the types the land had as it was sacrificed.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_landwalk_of: Some(Box::new(Objects::PermanentsPaidForCost)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}, Sacrifice a basic land: Target creature gains landwalk of each of the land types of the sacrificed land until end of turn. (It can't be blocked as long as defending player controls a land of any of those types.)"),
    )
}
