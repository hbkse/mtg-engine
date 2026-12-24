use crate::ids::PAGE_LOOSE_LEAF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Page, Loose Leaf: {T}: Add {C}.
// Grandeur — Discard another card named Page, Loose Leaf: Reveal cards from the top of your library until you reveal an instant or sorcery card. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PAGE_LOOSE_LEAF, "Page, Loose Leaf", "{2}")
        .also_type(Creature)
        .with_subtypes(&["Construct"])
        .with_pt(0, 2)
        .legendary()
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardMatching(
                    ObjectFilter::card_in_hand().named("Page, Loose Leaf"),
                )],
                vec![],
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().any_type(&[Instant, Sorcery]),
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            )
            .with_text("Grandeur — Discard another card named Page, Loose Leaf: Reveal cards from the top of your library until you reveal an instant or sorcery card. Put that card into your hand and the rest on the bottom of your library in a random order."),
        )
}
