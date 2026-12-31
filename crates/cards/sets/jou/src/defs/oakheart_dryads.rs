use crate::helpers::*;
use crate::ids::OAKHEART_DRYADS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Oakheart Dryads: Constellation — Whenever this creature or another enchantment you control enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OAKHEART_DRYADS,
        "Oakheart Dryads",
        "{2}{G}",
        &["Nymph", "Dryad"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, target creature gets +1/+1 until end of turn."),
    )
}
