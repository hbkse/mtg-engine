use crate::ids::PHANTOM_WINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Phantom Wings: Enchant creature
// Enchanted creature has flying.
// Sacrifice this Aura: Return enchanted creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PHANTOM_WINGS,
        "Phantom Wings",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::ReturnToHand(Objects::Attached),
        )
        .with_text("Sacrifice this Aura: Return enchanted creature to its owner's hand."),
    )
}
