use crate::helpers::*;
use crate::ids::FIENDISH_PANDA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Fiendish Panda: Whenever you gain life, put a +1/+1 counter on this creature. When this creature dies, return another target non-Bear creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIENDISH_PANDA,
        "Fiendish Panda",
        "{2}{W}{B}",
        &["Bear", "Demon"],
        3,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::gains_life(Who::You, false),
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("Whenever you gain life, put a +1/+1 counter on this creature."))
    .with_ability(Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::object(
            creature_card_in_your_graveyard()
                .not_subtype("Bear")
                .other()
                .max_mana_value_amount(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    ).with_text("When this creature dies, return another target non-Bear creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield."))
}
