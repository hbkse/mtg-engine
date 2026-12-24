use crate::ids::NIV_MIZZET_VISIONARY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Niv-Mizzet, Visionary: Flying. You have no maximum hand size. Whenever a source you control deals noncombat damage to an opponent, you draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_VISIONARY,
        "Niv-Mizzet, Visionary",
        "{4}{U}{R}",
        &["Dragon", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(Ability::triggered(
        Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any).you_control(), Some(false), DamageRecipient::Player(Who::Opponent)),
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::EventAmount,
        },
    ).with_text("Whenever a source you control deals noncombat damage to an opponent, you draw that many cards."))
}
