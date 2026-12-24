use crate::ids::ACQUIRED_MUTATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Acquired Mutation: Enchant creature
// Enchanted creature gets +2/+2 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// Whenever enchanted creature attacks, defending player gets two rad counters.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ACQUIRED_MUTATION,
        "Acquired Mutation",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rule 701.15b: goaded by this Aura's controller while it's attached.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::rad_counters(PlayerRef::DefendingPlayer, 2),
        )
        .with_text("Whenever enchanted creature attacks, defending player gets two rad counters."),
    )
}
