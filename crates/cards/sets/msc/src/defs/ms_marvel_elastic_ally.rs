use crate::helpers::*;
use crate::ids::MS_MARVEL_ELASTIC_ALLY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ms. Marvel, Elastic Ally: Reach
// When Ms. Marvel enters, target creature gets +2/+0 until end of turn.
// Whenever a creature you control with power greater than its base power deals combat damage to a player, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MS_MARVEL_ELASTIC_ALLY,
        "Ms. Marvel, Elastic Ally",
        "{2}{G/W}",
        &["Mutant", "Inhuman", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When Ms. Marvel enters, target creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        // Rule 208.4b: base power.
        Ability::triggered_once_per_turn(
            Trigger::deals_damage(
                creatures_you_control().power_above_base(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with power greater than its base power deals combat damage to a player, draw a card. This ability triggers only once each turn."),
    )
}
