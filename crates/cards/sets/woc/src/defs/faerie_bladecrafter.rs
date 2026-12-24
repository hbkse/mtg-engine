use crate::helpers::*;
use crate::ids::FAERIE_BLADECRAFTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Faerie Bladecrafter: Flying
// Whenever one or more Faeries you control deal combat damage to a player, put a +1/+1 counter on this creature.
// When this creature dies, each opponent loses X life and you gain X life, where X is its power.
pub fn card() -> CardDefinition {
    // Its power as it last existed on the battlefield (rule 608.2h).
    let power = Amount::at_least_zero(Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Power,
    });
    CardDefinition::creature(
        FAERIE_BLADECRAFTER,
        "Faerie Bladecrafter",
        "{2}{B}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Faerie").you_control()),
            ),
            vec![],
            plus_counter(Objects::This),
        )
        .with_text("Whenever one or more Faeries you control deal combat damage to a player, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: power.clone(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: power,
            },
        ]))
        .with_text("When this creature dies, each opponent loses X life and you gain X life, where X is its power."),
    )
}
