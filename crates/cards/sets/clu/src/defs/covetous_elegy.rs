use crate::helpers::*;
use crate::ids::COVETOUS_ELEGY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Covetous Elegy: Each player chooses up to two creatures they control, then sacrifices the rest. Then you create a tapped Treasure token for each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COVETOUS_ELEGY, "Covetous Elegy", "{4}{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: chosen in turn order, then sacrificed together.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::creature().controlled_by_that_player(),
                    count: Amount::Fixed(2),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::its_controller_sacrifices(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("chosen")),
            )),
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("clu", token_ids::TREASURE)),
                count: count(ObjectFilter::creature().opponent_controls()),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
