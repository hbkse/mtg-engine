use crate::helpers::*;
use crate::ids::CHANDRA_PYROGENIUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Pyrogenius: +2: Chandra deals 2 damage to each opponent.
// −3: Chandra deals 4 damage to target creature.
// −10: Chandra deals 6 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_PYROGENIUS,
        "Chandra, Pyrogenius",
        "{4}{R}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(2, vec![], each_opponent_damage(2))
            .with_text("+2: Chandra deals 2 damage to each opponent."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![TargetSpec::creature()], Effect::damage(4, 0))
            .with_text("−3: Chandra deals 4 damage to target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(6)),
                    (
                        DamageTo::Each(
                            ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                        ),
                        Amount::Fixed(6),
                    ),
                ],
            ),
        )
        .with_text("−10: Chandra deals 6 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls."),
    )
}
