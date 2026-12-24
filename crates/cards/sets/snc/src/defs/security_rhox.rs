use crate::helpers::*;
use crate::ids::SECURITY_RHOX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Security Rhox: You may pay {R}{G} rather than pay this spell's mana cost. Spend only mana produced by Treasures to cast it this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SECURITY_RHOX,
        "Security Rhox",
        "{2}{R}{G}",
        &["Rhino", "Warrior"],
        5,
        4,
    )
    .with_ability(
        Ability::alternative_cost(cost("{R}{G}"))
            .spending_only_mana_from(ObjectFilter::permanent().subtype("Treasure")),
    )
}
