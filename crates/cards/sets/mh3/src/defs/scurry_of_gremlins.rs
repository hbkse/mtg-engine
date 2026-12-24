use crate::helpers::{count, creatures_you_control, pump_team, token};
use crate::ids::SCURRY_OF_GREMLINS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Scurry of Gremlins: When this enchantment enters, create two 1/1 red Gremlin creature tokens. Then you get an amount of {E} (energy counters) equal to the number of creatures you control.
// Pay {E}{E}{E}{E}: Creatures you control get +1/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SCURRY_OF_GREMLINS, "Scurry of Gremlins", "{2}{R}{W}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("mh3", token_ids::GREMLIN_1_1_RED), 2),
                Effect::energy(PlayerRef::Controller, count(creatures_you_control())),
            ]))
            .with_text("When this enchantment enters, create two 1/1 red Gremlin creature tokens. Then you get an amount of {E} (energy counters) equal to the number of creatures you control."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(4)],
                vec![],
                Effect::seq(vec![
                    pump_team(1, 0),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Haste,
                    ),
                ]),
            )
            .with_text("Pay {E}{E}{E}{E}: Creatures you control get +1/+0 and gain haste until end of turn."),
        )
}
