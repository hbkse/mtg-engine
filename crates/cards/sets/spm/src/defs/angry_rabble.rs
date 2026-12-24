use crate::helpers::*;
use crate::ids::ANGRY_RABBLE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Angry Rabble: Trample
// Whenever you cast a spell with mana value 4 or greater, this creature deals 1 damage to each opponent.
// {5}{R}: Put two +1/+1 counters on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGRY_RABBLE,
        "Angry Rabble",
        "{1}{R}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, this creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::activated_sorcery(vec![mana("{5}{R}")], vec![], plus_one(Objects::This, 2))
            .with_text(
                "{5}{R}: Put two +1/+1 counters on this creature. Activate only as a sorcery.",
            ),
    )
}
