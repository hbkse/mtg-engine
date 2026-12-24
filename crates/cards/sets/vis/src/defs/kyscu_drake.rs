use crate::helpers::*;
use crate::ids::KYSCU_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kyscu Drake: Flying
// {G}: This creature gets +0/+1 until end of turn. Activate only once each turn.
// Sacrifice this creature and a creature named Spitting Drake: Search your library for a card named Viashivan Dragon, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KYSCU_DRAKE, "Kyscu Drake", "{3}{G}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated_once_per_turn(vec![mana("{G}")], vec![], Effect::pump_self(0, 1))
                .with_text("{G}: This creature gets +0/+1 until end of turn. Activate only once each turn."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::SacrificeThis,
                    Cost::SacrificeMatching(
                        ObjectFilter::creature()
                            .named("Spitting Drake")
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().named("Viashivan Dragon"),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("Sacrifice this creature and a creature named Spitting Drake: Search your library for a card named Viashivan Dragon, put that card onto the battlefield, then shuffle."),
        )
}
