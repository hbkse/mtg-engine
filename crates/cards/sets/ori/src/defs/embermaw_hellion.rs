use crate::ids::EMBERMAW_HELLION;
use mtg_engine_core::ability::{Ability, Instead, Keyword::Trample, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Embermaw Hellion: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// If another red source you control would deal damage to a permanent or player, it deals that much damage plus 1 to that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERMAW_HELLION,
        "Embermaw Hellion",
        "{3}{R}{R}",
        &["Hellion"],
        4,
        5,
    )
    .with_keywords(&[Trample])
    // Rule 614.1a: a replacement effect that modifies the damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any)
                .you_control()
                .color(Color::Red)
                .other(),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::plus(1),
    }))
}
