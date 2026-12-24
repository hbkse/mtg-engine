use crate::helpers::*;
use crate::ids::UNSHAKABLE_TAIL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Unshakable Tail: When this creature enters and at the beginning of your upkeep, surveil 1.
// Whenever one or more creature cards are put into your graveyard from your library, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {2}, Sacrifice a Clue: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSHAKABLE_TAIL,
        "Unshakable Tail",
        "{2}{B}",
        &["Zombie", "Detective"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![],
            Effect::surveil(1),
        )
        .with_text("When this creature enters and at the beginning of your upkeep, surveil 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .you_own(),
                    ),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever one or more creature cards are put into your graveyard from your library, investigate."),
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{2}"),
            Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Clue").you_control()),
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}, Sacrifice a Clue: Return this card from your graveyard to your hand.",
    ))
}
