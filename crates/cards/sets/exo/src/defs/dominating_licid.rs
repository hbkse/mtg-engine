use crate::helpers::*;
use crate::ids::DOMINATING_LICID;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dominating Licid: {1}{U}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMINATING_LICID,
        "Dominating Licid",
        "{1}{U}{U}",
        &["Licid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::become_aura_until_paid(cost("{U}")),
        )
        .with_text("{1}{U}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect."),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
