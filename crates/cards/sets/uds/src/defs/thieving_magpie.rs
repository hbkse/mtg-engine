use crate::ids::THIEVING_MAGPIE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thieving Magpie: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature deals damage to an opponent, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEVING_MAGPIE,
        "Thieving Magpie",
        "{2}{U}{U}",
        &["Bird"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals damage to an opponent, draw a card."),
    )
}
