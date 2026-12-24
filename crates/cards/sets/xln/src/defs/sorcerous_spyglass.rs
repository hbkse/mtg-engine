use crate::ids::SORCEROUS_SPYGLASS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sorcerous Spyglass: As this artifact enters, look at an opponent's hand, then choose any card name. Activated abilities of sources with the chosen name can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SORCEROUS_SPYGLASS, "Sorcerous Spyglass", "{2}")
        .with_ability(Ability::Static(StaticAbility::AsEntersChoose {
            kind: EnterChoiceKind::CardName,
            look_at_opponents_hand: true,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: false,
            abilities: vec![],
        }))
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any).chosen_name())
                .except_mana_abilities(),
        ))
}
