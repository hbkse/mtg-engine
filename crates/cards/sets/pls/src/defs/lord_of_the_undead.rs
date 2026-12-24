use crate::helpers::*;
use crate::ids::LORD_OF_THE_UNDEAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lord of the Undead: Other Zombie creatures get +1/+1.
// {1}{B}, {T}: Return target Zombie card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_OF_THE_UNDEAD,
        "Lord of the Undead",
        "{1}{B}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Zombie").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Zombie"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{B}, {T}: Return target Zombie card from your graveyard to your hand."),
    )
}
