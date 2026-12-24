use crate::helpers::*;
use crate::ids::COEURL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coeurl: {1}{W}, {T}: Tap target nonenchantment creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COEURL, "Coeurl", "{1}{W}", &["Cat", "Beast"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_type(CardType::Enchantment),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target nonenchantment creature."),
    )
}
