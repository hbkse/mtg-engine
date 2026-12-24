use crate::ids::SHOCKER_UNSHAKABLE;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shocker, Unshakable: During your turn, Shocker has first strike.
// Vibro-Shock Gauntlets — When Shocker enters, he deals 2 damage to target creature and 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOCKER_UNSHAKABLE,
        "Shocker, Unshakable",
        "{4}{R}{R}",
        &["Human", "Rogue", "Villain"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(2)), (DamageTo::Players(PlayerRef::ControllerOfTarget(0)), Amount::Fixed(2))]),
        )
        .with_text("Vibro-Shock Gauntlets — When Shocker enters, he deals 2 damage to target creature and 2 damage to that creature's controller."),
    )
}
