use crate::helpers::*;
use crate::ids::SOUL_SNARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Snare: {W}, Sacrifice this enchantment: Exile target creature that's attacking you or a planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOUL_SNARE, "Soul Snare", "{W}").with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking_you_or_your_planeswalker(),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{W}, Sacrifice this enchantment: Exile target creature that's attacking you or a planeswalker you control."),
    )
}
