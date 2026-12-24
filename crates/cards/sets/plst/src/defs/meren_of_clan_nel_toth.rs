use crate::helpers::*;
use crate::ids::MEREN_OF_CLAN_NEL_TOTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meren of Clan Nel Toth: Whenever another creature you control dies, you get an experience counter.
// At the beginning of your end step, choose target creature card in your graveyard. If that card's mana value is less than or equal to the number of experience counters you have, return it to the battlefield. Otherwise, put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEREN_OF_CLAN_NEL_TOTH, "Meren of Clan Nel Toth", "{2}{B}{G}", &["Human", "Shaman"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever another creature you control dies, you get an experience counter."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::card_in_graveyard()
                            .max_mana_value_amount(Amount::experience(PlayerRef::Controller)),
                    },
                    Effect::put_onto_battlefield(Objects::Target(0)),
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            )
            .with_text("At the beginning of your end step, choose target creature card in your graveyard. If that card's mana value is less than or equal to the number of experience counters you have, return it to the battlefield. Otherwise, put it into your hand."),
        )
}
