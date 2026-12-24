use crate::ids::GOBLIN_BOOM_KEG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Goblin Boom Keg: At the beginning of your upkeep, sacrifice this artifact.
// When this artifact is put into a graveyard from the battlefield, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOBLIN_BOOM_KEG, "Goblin Boom Keg", "{4}")
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of your upkeep, sacrifice this artifact."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![TargetSpec::any_target()],
            Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Fixed(3) },
        )
        .with_text("When this artifact is put into a graveyard from the battlefield, it deals 3 damage to any target."),
    )
}
