use crate::helpers::*;
use crate::ids::ALELA_CUNNING_CONQUEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alela, Cunning Conqueror: Flying
// Whenever you cast your first spell during each opponent's turn, create a 1/1 black Faerie Rogue creature token with flying.
// Whenever one or more Faeries you control deal combat damage to a player, goad target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALELA_CUNNING_CONQUEROR,
        "Alela, Cunning Conqueror",
        "{2}{U}{B}",
        &["Faerie", "Warlock"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            Effect::create_tokens(token("woc", token_ids::FAERIE_ROGUE_1_1_BLACK), 1),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, create a 1/1 black Faerie Rogue creature token with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Faerie").you_control()),
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("Whenever one or more Faeries you control deal combat damage to a player, goad target creature that player controls."),
    )
}
