use crate::ids::FIREBLAST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fireblast: You may sacrifice two Mountains rather than pay this spell's mana cost.
// Fireblast deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIREBLAST, "Fireblast", "{4}{R}{R}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::sacrifice_permanents(
                ObjectFilter::permanent().subtype("Mountain").you_control(),
                2,
                vec![],
            )],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
