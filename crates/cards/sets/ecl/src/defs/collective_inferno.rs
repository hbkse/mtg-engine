use crate::ids::COLLECTIVE_INFERNO;
use mtg_engine_core::ability::{
    Ability, EnterChoiceKind, Instead, Keyword, ProposedEvent, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Collective Inferno: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// As this enchantment enters, choose a creature type.
// Double all damage that sources you control of the chosen type would deal.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLLECTIVE_INFERNO, "Collective Inferno", "{3}{R}{R}")
        .with_keywords(&[Keyword::Convoke])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        // Rule 614.1a: a replacement effect doubling the damage.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::in_zone(FilterZone::Any)
                    .you_control()
                    .chosen_type(),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        }))
}
