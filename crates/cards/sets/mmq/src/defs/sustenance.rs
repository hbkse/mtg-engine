use crate::helpers::*;
use crate::ids::SUSTENANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sustenance: {1}, Sacrifice a land: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUSTENANCE, "Sustenance", "{1}{G}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{1}, Sacrifice a land: Target creature gets +1/+1 until end of turn."),
    )
}
