use crate::helpers::*;
use crate::ids::SISTER_HOSPITALLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Sister Hospitaller: Medicus Ministorum — When this creature enters, return target creature card from your graveyard to the battlefield. You gain life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SISTER_HOSPITALLER, "Sister Hospitaller", "{4}{W}{B}", &["Human", "Cleric"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)),
                // The card's, not the permanent's (it may enter as a copy).
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity { of: Objects::Target(0), what: Quantity::CardManaValue },
                },
            ]),
        )
        .with_text("Medicus Ministorum — When this creature enters, return target creature card from your graveyard to the battlefield. You gain life equal to its mana value."),
    )
}
