use crate::ids::OPHIDIAN_EYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ophidian Eye: Flash
// Enchant creature
// Whenever enchanted creature deals damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        OPHIDIAN_EYE,
        "Ophidian Eye",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever enchanted creature deals damage to an opponent, you may draw a card."),
    )
}
