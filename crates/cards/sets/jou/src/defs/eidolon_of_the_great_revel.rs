use crate::ids::EIDOLON_OF_THE_GREAT_REVEL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Eidolon of the Great Revel: Whenever a player casts a spell with mana value 3 or less, this creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_THE_GREAT_REVEL,
        "Eidolon of the Great Revel",
        "{R}{R}",
        &["Spirit"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().max_mana_value(3)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a player casts a spell with mana value 3 or less, this creature deals 2 damage to that player."),
    )
}
