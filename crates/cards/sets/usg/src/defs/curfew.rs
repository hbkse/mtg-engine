use crate::helpers::*;
use crate::ids::CURFEW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Curfew: Each player returns a creature they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURFEW, "Curfew", "{U}")
        // Rule 101.4: each player chooses in turn order, then the creatures return together.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature().controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
}
