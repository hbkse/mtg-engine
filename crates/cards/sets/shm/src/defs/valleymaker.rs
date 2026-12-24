use crate::helpers::*;
use crate::ids::VALLEYMAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Valleymaker: {T}, Sacrifice a Mountain: This creature deals 3 damage to target creature.
// {T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}.
pub fn card() -> CardDefinition {
    let sacrifice =
        |land: &str| Cost::SacrificeMatching(ObjectFilter::permanent().subtype(land).you_control());
    CardDefinition::creature(
        VALLEYMAKER,
        "Valleymaker",
        "{5}{R/G}",
        &["Giant", "Shaman"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, sacrifice("Mountain")],
            vec![TargetSpec::creature()],
            Effect::damage(3, 0),
        )
        .with_text("{T}, Sacrifice a Mountain: This creature deals 3 damage to target creature."),
    )
    // Rules 605.1a / 106.4: a mana ability (no target) whose mana goes to
    // the player chosen as it's activated.
    .with_ability(mana_ability(
        vec![Cost::Tap, sacrifice("Forest")],
        Effect::ForEachPlayer {
            players: PlayerRef::ChosenForManaAbility,
            effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Green,
                ManaType::Green,
                ManaType::Green,
            ]))),
        },
    ))
}
