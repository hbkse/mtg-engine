use crate::ids::PARIAH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pariah: Enchant creature
// All damage that would be dealt to you is dealt to enchanted creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PARIAH, "Pariah", "{2}{W}", ObjectFilter::creature()).with_ability(
        Ability::Static(mtg_engine_core::ability::StaticAbility::Replace {
            event: mtg_engine_core::ability::ProposedEvent::damage_to_player(
                mtg_engine_core::ability::Who::You,
                None,
                None,
            ),
            instead: mtg_engine_core::ability::Instead::RedirectTo(ObjectFilter::attached()),
        }),
    )
}
