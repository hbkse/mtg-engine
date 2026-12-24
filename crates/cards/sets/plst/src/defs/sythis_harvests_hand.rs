use crate::ids::SYTHIS_HARVESTS_HAND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sythis, Harvest's Hand: Whenever you cast an enchantment spell, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYTHIS_HARVESTS_HAND,
        "Sythis, Harvest's Hand",
        "{G}{W}",
        &["Nymph"],
        1,
        2,
    )
    .also_type(CardType::Enchantment)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("Whenever you cast an enchantment spell, you gain 1 life and draw a card."),
    )
}
