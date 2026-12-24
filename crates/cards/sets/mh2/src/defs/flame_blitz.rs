use crate::ids::FLAME_BLITZ;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flame Blitz: At the beginning of your end step, this enchantment deals 5 damage to each planeswalker.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLAME_BLITZ, "Flame Blitz", "{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
                    amount: Amount::Fixed(5),
                },
            )
            .with_text("At the beginning of your end step, this enchantment deals 5 damage to each planeswalker."),
        )
        .with_ability(Ability::cycling("{2}"))
}
