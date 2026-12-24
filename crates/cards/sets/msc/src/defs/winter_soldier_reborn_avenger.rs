use crate::helpers::*;
use crate::ids::WINTER_SOLDIER_REBORN_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Winter Soldier, Reborn Avenger: Whenever Winter Soldier attacks, return target creature card with mana value less than or equal to Winter Soldier's power from your graveyard to the battlefield. If a Hero enters this way, it enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_SOLDIER_REBORN_AVENGER,
        "Winter Soldier, Reborn Avenger",
        "{4}{W}",
        &["Human", "Soldier", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            )],
            Effect::seq(vec![
                // Rules 614.1c / 614.12: judged as it would exist on the battlefield.
                Effect::EntersWithCounters {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Hero"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::put_onto_battlefield(Objects::Target(0)),
            ]),
        )
        .with_text("Whenever Winter Soldier attacks, return target creature card with mana value less than or equal to Winter Soldier's power from your graveyard to the battlefield. If a Hero enters this way, it enters with an additional +1/+1 counter on it."),
    )
}
