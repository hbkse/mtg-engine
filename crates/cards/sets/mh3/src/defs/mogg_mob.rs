use crate::ids::MOGG_MOB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mogg Mob: Sacrifice this creature: It deals 3 damage divided as you choose among one, two, or three targets.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_MOB, "Mogg Mob", "{R}{R}{R}", &["Goblin"], 3, 3).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target().divided_among_at_most(3, 3)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_text("Sacrifice this creature: It deals 3 damage divided as you choose among one, two, or three targets."),
    )
}
