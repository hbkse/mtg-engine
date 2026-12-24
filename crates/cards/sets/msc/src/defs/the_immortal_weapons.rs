use crate::helpers::*;
use crate::ids::THE_IMMORTAL_WEAPONS;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Immortal Weapons: When The Immortal Weapons enter, return target instant or sorcery card from your graveyard to your hand.
// Whenever you cast a noncreature spell, target creature gets +2/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_IMMORTAL_WEAPONS,
        "The Immortal Weapons",
        "{4}{R}",
        &["Human", "Warrior", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When The Immortal Weapons enter, return target instant or sorcery card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 0, Menace),
        )
        .with_text("Whenever you cast a noncreature spell, target creature gets +2/+0 and gains menace until end of turn."),
    )
}
