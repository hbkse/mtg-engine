use crate::ids::WATCHDOG;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Watchdog: This creature blocks each combat if able.
// As long as this creature is untapped, all creatures attacking you get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATCHDOG, "Watchdog", "{3}", &["Dog"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::BlocksIfAble,
        }))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(false),
            },
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().attacking_player(ControllerFilter::You),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(0),
            },
        ))
}
