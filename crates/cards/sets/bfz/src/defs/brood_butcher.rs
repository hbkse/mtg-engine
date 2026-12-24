use crate::helpers::*;
use crate::ids::BROOD_BUTCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brood Butcher: Devoid (This card has no color.)
// When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
// {B}{G}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROOD_BUTCHER, "Brood Butcher", "{3}{B}{G}", &["Eldrazi", "Drone"], 3, 3)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}{G}"), Cost::SacrificeMatching(ObjectFilter::creature().you_control())],
                vec![TargetSpec::creature()],
                Effect::pump(0, -2, -2),
            )
            .with_text("{B}{G}, Sacrifice a creature: Target creature gets -2/-2 until end of turn."),
        )
}
