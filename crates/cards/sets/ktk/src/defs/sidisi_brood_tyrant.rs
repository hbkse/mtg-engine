use crate::helpers::*;
use crate::ids::SIDISI_BROOD_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Sidisi, Brood Tyrant: Whenever Sidisi enters or attacks, mill three cards.
// Whenever one or more creature cards are put into your graveyard from your library, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIDISI_BROOD_TYRANT, "Sidisi, Brood Tyrant", "{1}{B}{G}{U}", &["Snake", "Shaman"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(3) },
        )
        .with_text("Whenever Sidisi enters or attacks, mill three cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature).you_own()),
            ),
            vec![],
            Effect::create_tokens(token("ktk", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Whenever one or more creature cards are put into your graveyard from your library, create a 2/2 black Zombie creature token."),
    )
}
