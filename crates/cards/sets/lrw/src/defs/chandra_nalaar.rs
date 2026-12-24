use crate::ids::CHANDRA_NALAAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra Nalaar: +1: Chandra Nalaar deals 1 damage to target player or planeswalker.
// −X: Chandra Nalaar deals X damage to target creature.
// −8: Chandra Nalaar deals 10 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(CHANDRA_NALAAR, "Chandra Nalaar", "{3}{R}{R}", "Chandra", 6)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text("+1: Chandra Nalaar deals 1 damage to target player or planeswalker."),
        )
        .with_ability(
            Ability::loyalty_minus_x(
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
            .with_text("−X: Chandra Nalaar deals X damage to target creature."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![TargetSpec::player_or_planeswalker()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Target(0),
                        DamageTo::Each(
                            ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                        ),
                    ]),
                    amount: Amount::Fixed(10),
                },
            )
            .with_text("−8: Chandra Nalaar deals 10 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls."),
        )
}
