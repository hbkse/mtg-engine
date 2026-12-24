use crate::helpers::*;
use crate::ids::DEPTH_CHARGE_COLOSSUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Depth Charge Colossus: Prototype {4}{U}{U} — 6/6 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// This creature doesn't untap during your untap step.
// {3}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEPTH_CHARGE_COLOSSUS,
        "Depth Charge Colossus",
        "{9}",
        &["Dreadnought"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{4}{U}{U}", 6, 6)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], Effect::Untap(Objects::This))
            .with_text("{3}: Untap this creature."),
    )
}
