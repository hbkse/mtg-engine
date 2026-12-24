use crate::helpers::*;
use crate::ids::REALITY_TWIST;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Reality Twist: Cumulative upkeep {1}{U}{U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// If tapped for mana, Plains produce {R}, Swamps produce {G}, Mountains produce {W}, and Forests produce {B} instead of any other type.
pub fn card() -> CardDefinition {
    let produces = |land_type: &str, mana: ManaType| StaticAbility::Replace {
        event: ProposedEvent::tapped_for_mana(ObjectFilter::permanent().subtype(land_type)),
        instead: Instead::ProducesType {
            options: vec![mana],
            amount: None,
        },
    };
    CardDefinition::enchantment(REALITY_TWIST, "Reality Twist", "{U}{U}{U}")
        .with_ability(Ability::cumulative_upkeep("{1}{U}{U}"))
        .with_ability(
            // Rules 106.12b / 614.1a.
            Ability::Static(produces("Plains", ManaType::Red)),
        )
        .with_ability(Ability::Static(produces("Swamp", ManaType::Green)))
        .with_ability(Ability::Static(produces("Mountain", ManaType::White)))
        .with_ability(Ability::Static(produces("Forest", ManaType::Black)))
}
