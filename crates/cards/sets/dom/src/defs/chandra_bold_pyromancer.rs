use crate::helpers::*;
use crate::ids::CHANDRA_BOLD_PYROMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Chandra, Bold Pyromancer: +1: Add {R}{R}. Chandra deals 2 damage to target player.
// −3: Chandra deals 3 damage to target creature or planeswalker.
// −7: Chandra deals 10 damage to target player and each creature and planeswalker they control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_BOLD_PYROMANCER,
        "Chandra, Bold Pyromancer",
        "{4}{R}{R}",
        "Chandra",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
                Effect::damage(2, 0),
            ]),
        )
        .with_text("+1: Add {R}{R}. Chandra deals 2 damage to target player."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(3, 0),
        )
        .with_text("−3: Chandra deals 3 damage to target creature or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Target(0),
                    DamageTo::Each(creature_or_planeswalker().controlled_by_target(0)),
                ]),
                amount: Amount::Fixed(10),
            },
        )
        .with_text("−7: Chandra deals 10 damage to target player and each creature and planeswalker they control."),
    )
}
