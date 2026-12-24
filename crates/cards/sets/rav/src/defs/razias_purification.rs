use crate::ids::RAZIAS_PURIFICATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razia's Purification: Each player chooses three permanents they control, then sacrifices the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAZIAS_PURIFICATION, "Razia's Purification", "{4}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::permanent().controlled_by_that_player(),
                    count: Amount::Fixed(3),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::its_controller_sacrifices(Objects::Matching(
                ObjectFilter::permanent().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
