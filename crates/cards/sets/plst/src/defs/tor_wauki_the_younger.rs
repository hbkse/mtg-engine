use crate::helpers::*;
use crate::ids::TOR_WAUKI_THE_YOUNGER;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tor Wauki the Younger: Reach, lifelink
// If another source you control would deal noncombat damage to a permanent or player, it deals that much damage plus 1 to that permanent or player instead.
// Whenever you cast an instant or sorcery spell, Tor Wauki deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOR_WAUKI_THE_YOUNGER,
        "Tor Wauki the Younger",
        "{3}{B}{R}",
        &["Human", "Archer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Lifelink])
    // Rule 614.1a: a replacement effect that modifies the damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: ObjectFilter::in_zone(FilterZone::Any).you_control().other(),
            opponents_only: false,
            to_player: None,
            combat: Some(false),
        },
        instead: Instead::plus(1),
    }))
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever you cast an instant or sorcery spell, Tor Wauki deals 2 damage to any target."),
    )
}
