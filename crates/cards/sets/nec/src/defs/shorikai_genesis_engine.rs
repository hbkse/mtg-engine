use crate::helpers::*;
use crate::ids::SHORIKAI_GENESIS_ENGINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shorikai, Genesis Engine: {1}, {T}: Draw two cards, then discard a card. Create a 1/1 colorless Pilot creature token with "This token crews Vehicles as though its power were 2 greater."
// Crew 8 (Tap any number of creatures you control with total power 8 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHORIKAI_GENESIS_ENGINE,
        "Shorikai, Genesis Engine", "{2}{W}{U}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(8, 8)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2), discard(1),
                    Effect::create_tokens(
                        token(
                            "nec",
                            token_ids::PILOT_1_1_COLORLESS_THIS_CREATURE_CREWS_VEHICLES,
                        ),
                        1,
                    ),
                ]),
            )
            .with_text("{1}, {T}: Draw two cards, then discard a card. Create a 1/1 colorless Pilot creature token with \"This token crews Vehicles as though its power were 2 greater.\""),
        )
        .with_ability(Ability::crew(8))
}
