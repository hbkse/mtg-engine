use crate::helpers::*;
use crate::ids::MONSTROSITY_OF_THE_LAKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Monstrosity of the Lake: When Monstrosity of the Lake enters, you may pay {5}. If you do, tap all creatures your opponents control, then put a stun counter on each of those creatures. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONSTROSITY_OF_THE_LAKE, "Monstrosity of the Lake", "{4}{U}", &["Kraken"], 4, 6)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{5}"),
                    life: 0,
                },
                // "Each of those creatures": all of them, those already
                // tapped included.
                then: Some(Box::new(Effect::seq(vec![
                    Effect::call("those", Objects::Matching(opponents_creatures())),
                    tap_and_stun(Objects::named("those")),
                ]))),
                otherwise: None,
            })
            .with_text("When Monstrosity of the Lake enters, you may pay {5}. If you do, tap all creatures your opponents control, then put a stun counter on each of those creatures."),
        )
        .with_ability(Ability::typecycling("Island", "{2}"))
}
