use crate::helpers::*;
use crate::ids::INVIGORATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invigorate: If you control a Forest, rather than pay this spell's mana cost, you may have an opponent gain 3 life.
// Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVIGORATE, "Invigorate", "{2}{G}")
        // Rules 118.9 / 119.7.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Forest"),
                1,
            )),
            additional: vec![Cost::OpponentGainsLife(3)],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 4, 4))
}
