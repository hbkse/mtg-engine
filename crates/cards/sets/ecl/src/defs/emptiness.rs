use crate::helpers::{creature_card_in_your_graveyard, spent_two};
use crate::ids::EMPTINESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Emptiness: When this creature enters, if {W}{W} was spent to cast it, return target creature card with mana value 3 or less from your graveyard to the battlefield.
// When this creature enters, if {B}{B} was spent to cast it, put three -1/-1 counters on up to one target creature.
// Evoke {W/B}{W/B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPTINESS,
        "Emptiness",
        "{4}{W/B}{W/B}",
        &["Elemental", "Incarnation"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::White),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this creature enters, if {W}{W} was spent to cast it, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Black),
            vec![TargetSpec::creature().optional()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, if {B}{B} was spent to cast it, put three -1/-1 counters on up to one target creature."),
    )
    .evoke("{W/B}{W/B}")
}
