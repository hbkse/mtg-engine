use crate::helpers::*;
use crate::ids::DEFOSSILIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Defossilize: Return target creature card from your graveyard to the battlefield. That creature explores, then it explores again. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard. Then repeat this process.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEFOSSILIZE, "Defossilize", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            // The creature it returned, kept as the explores move cards.
            Effect::Repeat {
                times: Amount::Fixed(2),
                effect: Box::new(Effect::explores(Objects::named("entered"))),
            },
        ]),
    )
}
