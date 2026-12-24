use crate::ids::BLOOD_OF_THE_MARTYR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Blood of the Martyr: Until end of turn, if damage would be dealt to any creature, you may have that damage dealt to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOD_OF_THE_MARTYR, "Blood of the Martyr", "{W}{W}{W}").spell(
        vec![],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any),
                Some(ObjectFilter::creature()),
                None,
            ),
            instead: Instead::Optional(Box::new(Instead::RedirectToYou)),
        })]),
    )
}
