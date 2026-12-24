use crate::ids::CROWN_HUNTER_HIRELING;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Crown-Hunter Hireling: When this creature enters, you become the monarch.
// This creature can't attack unless defending player is the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROWN_HUNTER_HIRELING,
        "Crown-Hunter Hireling",
        "{4}{R}",
        &["Ogre", "Mercenary"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    // The defending player is "you" in the condition.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantAttackUnlessDefendingPlayer(Condition::you_are_the_monarch()),
    }))
}
