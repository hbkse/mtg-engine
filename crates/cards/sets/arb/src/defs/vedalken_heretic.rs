use crate::ids::VEDALKEN_HERETIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vedalken Heretic: Whenever this creature deals damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_HERETIC,
        "Vedalken Heretic",
        "{G}{U}",
        &["Vedalken", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, you may draw a card."),
    )
}
