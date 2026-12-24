use crate::helpers::*;
use crate::ids::KRENKO_TIN_STREET_KINGPIN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Krenko, Tin Street Kingpin: Whenever Krenko attacks, put a +1/+1 counter on it, then create a number of 1/1 red Goblin creature tokens equal to Krenko's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRENKO_TIN_STREET_KINGPIN, "Krenko, Tin Street Kingpin", "{2}{R}", &["Goblin"], 1, 2).legendary().with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("war", token_ids::GOBLIN_1_1_RED),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                ),
            ]),
        )
        .with_text("Whenever Krenko attacks, put a +1/+1 counter on it, then create a number of 1/1 red Goblin creature tokens equal to Krenko's power."),
    )
}
