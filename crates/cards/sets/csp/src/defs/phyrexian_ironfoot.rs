use crate::helpers::*;
use crate::ids::PHYREXIAN_IRONFOOT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Ironfoot: This creature doesn't untap during your untap step.
// {1}{S}: Untap this creature. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_IRONFOOT,
        "Phyrexian Ironfoot",
        "{3}",
        &["Phyrexian", "Construct"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(vec![mana("{1}{S}")], vec![], Effect::Untap(Objects::This))
            .with_text("{1}{S}: Untap this creature."),
    )
}
