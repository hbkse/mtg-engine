use crate::helpers::*;
use crate::ids::PRESS_THE_ENEMY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Press the Enemy: Return target spell or nonland permanent an opponent controls to its owner's hand. You may cast an instant or sorcery spell with equal or lesser mana value from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRESS_THE_ENEMY, "Press the Enemy", "{2}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::spell().opponent_controls(),
                nonland_permanent().opponent_controls(),
            ]),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::CastIfAble {
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                less: 0,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                // The spell as cast (601.3), against the returned object as it
                // last was (608.2h): a spell's X is what was chosen for it, a
                // permanent's is 0 (202.3e).
                spells: Some(
                    instant_or_sorcery_spell().max_mana_value_amount(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    }),
                ),
            },
        ]),
    )
}
