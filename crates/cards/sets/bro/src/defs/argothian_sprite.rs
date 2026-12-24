use crate::helpers::*;
use crate::ids::ARGOTHIAN_SPRITE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Argothian Sprite: This creature can't be blocked by artifact creatures.
// {7}: Put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_SPRITE,
        "Argothian Sprite",
        "{1}{G}",
        &["Faerie"],
        2,
        2,
    )
    // Rule 509.1b: a restriction on blocking it, by artifact creatures.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        ),
    }))
    .with_ability(
        Ability::activated(vec![mana("{7}")], vec![], plus_one(Objects::This, 2))
            .with_text("{7}: Put two +1/+1 counters on this creature."),
    )
}
