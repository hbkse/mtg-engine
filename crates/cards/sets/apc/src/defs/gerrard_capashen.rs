use crate::helpers::*;
use crate::ids::GERRARD_CAPASHEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gerrard Capashen: At the beginning of your upkeep, you gain 1 life for each card in target opponent's hand.
// {3}{W}: Tap target creature. Activate only if Gerrard Capashen is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GERRARD_CAPASHEN, "Gerrard Capashen", "{3}{W}{W}", &["Human", "Soldier"], 3, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::opponent()],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
                },
            )
            .with_text("At the beginning of your upkeep, you gain 1 life for each card in target opponent's hand."),
        )
        .with_ability(
            activated(
                vec![mana("{3}{W}")],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
                false,
                false,
                Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().attacking(),
                }),
            )
            .with_text("{3}{W}: Tap target creature. Activate only if Gerrard Capashen is attacking."),
        )
}
