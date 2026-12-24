use crate::helpers::*;
use crate::ids::NIV_MIZZET_DRACOGENIUS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niv-Mizzet, Dracogenius: Flying
// Whenever Niv-Mizzet deals damage to a player, you may draw a card.
// {U}{R}: Niv-Mizzet deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_DRACOGENIUS,
        "Niv-Mizzet, Dracogenius",
        "{2}{U}{U}{R}{R}",
        &["Dragon", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever Niv-Mizzet deals damage to a player, you may draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{U}{R}: Niv-Mizzet deals 1 damage to any target."),
    )
}
