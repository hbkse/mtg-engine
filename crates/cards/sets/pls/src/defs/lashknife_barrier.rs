use crate::ids::LASHKNIFE_BARRIER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lashknife Barrier: When this enchantment enters, draw a card.
// If a source would deal damage to a creature you control, it deals that much damage minus 1 to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LASHKNIFE_BARRIER, "Lashknife Barrier", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any),
                Some(ObjectFilter::creature().you_control()),
                None,
            ),
            instead: Instead::plus(-1),
        }))
}
