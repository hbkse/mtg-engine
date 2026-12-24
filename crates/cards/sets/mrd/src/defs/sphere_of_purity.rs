use crate::ids::SPHERE_OF_PURITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Sphere of Purity: If an artifact would deal damage to you, prevent 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHERE_OF_PURITY, "Sphere of Purity", "{3}{W}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }),
    )
}
