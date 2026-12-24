use crate::helpers::*;
use crate::ids::DARKSTEEL_MONOLITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Darksteel Monolith: Indestructible
// Once each turn, you may pay {0} rather than pay the mana cost for a colorless spell you cast from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_MONOLITH, "Darksteel Monolith", "{8}")
        .with_keywords(&[Keyword::Indestructible])
        // Rule 118.9: {0} is an alternative cost, not "without paying its
        // mana cost"; once each turn for this permanent.
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::card_in_hand().colorless(),
            cost: cost("{0}"),
            once_each_turn: true,
            casters: Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }))
}
