use crate::helpers::*;
use crate::ids::BIDENT_OF_THASSA;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Bident of Thassa: Whenever a creature you control deals combat damage to a player, you may draw a card.
// {1}{U}, {T}: Creatures your opponents control attack this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BIDENT_OF_THASSA, "Bident of Thassa", "{2}{U}{U}")
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever a creature you control deals combat damage to a player, you may draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![],
                // Rules 508.1d / 611.2c: a requirement for the turn, so it
                // also covers creatures they get later.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: opponents_creature(),
                    restriction: mtg_engine_core::ability::Restriction::attacks_this_turn_if_able(),
                })]),
            )
            .with_text("{1}{U}, {T}: Creatures your opponents control attack this turn if able."),
        )
}
