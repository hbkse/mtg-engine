use crate::helpers::*;
use crate::ids::QUAG_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Quag Feast: Choose target creature, planeswalker, or Vehicle. Mill two cards, then destroy the chosen permanent if its mana value is less than or equal to the number of cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUAG_FEAST, "Quag Feast", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            planeswalker(),
            ObjectFilter::permanent().subtype("Vehicle"),
        ]))],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value_amount(count(
                        ObjectFilter::card_in_graveyard().you_control(),
                    )),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
        ]),
    )
}
