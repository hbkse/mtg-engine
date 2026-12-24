use crate::ids::BURN_BURN_TREE_AND_FERN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burn, Burn, Tree and Fern: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — This Saga deals 6 damage to target creature an opponent controls.
// II — Destroy target artifact an opponent controls.
// III, IV — Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        BURN_BURN_TREE_AND_FERN,
        "Burn, Burn, Tree and Fern",
        "{3}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::damage(6, 0),
        )
        .with_text("I — This Saga deals 6 damage to target creature an opponent controls."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("II — Destroy target artifact an opponent controls."),
    )
    .with_ability(
        Ability::chapter(&[3, 4], vec![], Effect::add_mana(ManaType::Red))
            .with_text("III, IV — Add {R}."),
    )
}
