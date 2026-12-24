use crate::ids::CHANDRAS_PYRELING;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chandra's Pyreling: Whenever a source you control deals noncombat damage to an opponent, this creature gets +1/+0 and gains double strike until end of turn. (It deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_PYRELING,
        "Chandra's Pyreling",
        "{1}{R}",
        &["Elemental", "Lizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).you_control(),
                Some(false),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
            ]),
        )
        .with_text("Whenever a source you control deals noncombat damage to an opponent, this creature gets +1/+0 and gains double strike until end of turn."),
    )
}
