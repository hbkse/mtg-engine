use crate::helpers::*;
use crate::ids::GRAVE_UPHEAVAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Upheaval: Put target creature card from a graveyard onto the battlefield under your control. It gains haste.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRAVE_UPHEAVAL, "Grave Upheaval", "{4}{B}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                // Rule 611.2a: no duration, so indefinitely.
                gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
