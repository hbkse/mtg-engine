use crate::helpers::*;
use crate::ids::SPARE_FROM_EVIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spare from Evil: Creatures you control gain protection from non-Human creatures until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPARE_FROM_EVIL, "Spare from Evil", "{1}{W}").spell(
        vec![],
        // Rule 611.2c: the creatures you control as it resolves.
        Effect::gain_ability(
            Objects::Matching(creatures_you_control()),
            Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Creature)
                    .not_subtype("Human"),
            ),
        ),
    )
}
