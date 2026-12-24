use crate::helpers::*;
use crate::ids::LIEUTENANT_COMMANDER_DATA;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Lieutenant Commander Data: Whenever a player casts a noncreature spell, put a +1/+1 counter on Lieutenant Commander Data.
// {1}, Remove three counters from among creatures you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIEUTENANT_COMMANDER_DATA,
        "Lieutenant Commander Data",
        "{2}{U}",
        &["Android", "Scientist"],
        2,
        2,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, noncreature_spell()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a player casts a noncreature spell, put a +1/+1 counter on Lieutenant Commander Data."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::remove_counters_from(creatures_you_control(), None, 3),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, Remove three counters from among creatures you control: Draw a card."),
    )
}
