use crate::ids::JAYA_VENERATED_FIREMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Jaya, Venerated Firemage: If another red source you control would deal damage to a permanent or player, it deals that much damage plus 1 to that permanent or player instead.
// −2: Jaya deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JAYA_VENERATED_FIREMAGE,
        "Jaya, Venerated Firemage",
        "{4}{R}",
        "Jaya",
        5,
    )
    .legendary()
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
    .with_ability(
        Ability::loyalty(-2, vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_text("−2: Jaya deals 2 damage to any target."),
    )
}
