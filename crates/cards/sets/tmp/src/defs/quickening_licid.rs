use crate::helpers::*;
use crate::ids::QUICKENING_LICID;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quickening Licid: {1}{W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {W} to end this effect.
// Enchanted creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKENING_LICID,
        "Quickening Licid",
        "{1}{W}",
        &["Licid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::become_aura_until_paid(cost("{W}")),
        )
        .with_text("{1}{W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {W} to end this effect."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
    }))
}
