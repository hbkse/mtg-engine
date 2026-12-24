use crate::helpers::*;
use crate::ids::LOTLETH_TROLL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lotleth Troll: Trample
// Discard a creature card: Put a +1/+1 counter on this creature.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTLETH_TROLL,
        "Lotleth Troll",
        "{B}{G}",
        &["Zombie", "Troll"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Creature),
            )],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Discard a creature card: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
