use crate::helpers::*;
use crate::ids::GIGGLING_SKITTERSPIKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Giggling Skitterspike: Indestructible
// Whenever this creature attacks, blocks, or becomes the target of a spell, it deals damage equal to its power to each opponent.
// {5}: Monstrosity 5. (If this creature isn't monstrous, put five +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGGLING_SKITTERSPIKE,
        "Giggling Skitterspike",
        "{4}",
        &["Toy"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .source(ObjectFilter::spell()),
                ),
            ]),
            vec![],
            deals_its(Objects::This, PlayerRef::EachOpponent, Quantity::Power),
        )
        .with_text("Whenever this creature attacks, blocks, or becomes the target of a spell, it deals damage equal to its power to each opponent."),
    )
    .with_ability(Ability::monstrosity(5, "{5}"))
}
