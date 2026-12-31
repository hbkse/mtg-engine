use crate::ids::VINDICTIVE_MOB;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vindictive Mob: When this creature enters, sacrifice a creature.
// This creature can't be blocked by Saprolings.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINDICTIVE_MOB,
        "Vindictive Mob",
        "{4}{B}{B}",
        &["Human", "Berserker"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::PlayerSacrifices {
            player: PlayerRef::Controller,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, sacrifice a creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Saproling")),
    }))
}
