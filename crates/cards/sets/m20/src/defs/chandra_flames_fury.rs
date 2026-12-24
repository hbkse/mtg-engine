use crate::ids::CHANDRA_FLAMES_FURY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Flame's Fury: +1: Chandra deals 2 damage to any target.
// −2: Chandra deals 4 damage to target creature and 2 damage to that creature's controller.
// −8: Chandra deals 10 damage to target player and each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_FLAMES_FURY,
        "Chandra, Flame's Fury",
        "{4}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_text("+1: Chandra deals 2 damage to any target."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(4)), (DamageTo::Players(PlayerRef::ControllerOfTarget(0)), Amount::Fixed(2))]),
        )
        .with_text("−2: Chandra deals 4 damage to target creature and 2 damage to that creature's controller."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                ]),
                amount: Amount::Fixed(10),
            },
        )
        .with_text("−8: Chandra deals 10 damage to target player and each creature that player controls."),
    )
}
