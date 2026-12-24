use crate::helpers::*;
use crate::ids::EXOTIC_PETS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Exotic Pets: Create two 1/1 blue Fish creature tokens with "This token can't be blocked." Then for each kind of counter among creatures you control, put a counter of that kind on either of those tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXOTIC_PETS, "Exotic Pets", "{1}{W}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(
                token("snc", token_ids::FISH_1_1_BLUE_THIS_CREATURE_CANT_BE),
                2,
            )
            .named("created"),
            // Rules 122.1 / 122.6: one counter of each kind, each on one of
            // those tokens of the controller's choice.
            Effect::CounterOfEachKindAmong {
                among: ObjectFilter::creature().you_control(),
                onto: Objects::named("created"),
            },
        ]),
    )
}
