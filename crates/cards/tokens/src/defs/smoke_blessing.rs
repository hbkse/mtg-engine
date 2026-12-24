use crate::token_ids::TREASURE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A red Aura enchantment token named Smoke Blessing with enchant creature
/// and "When enchanted creature dies, it deals 1 damage to its controller
/// and you create a Treasure token."
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Smoke Blessing", &["Aura"]);
    token.types = vec![CardType::Enchantment];
    token.colors = vec![Color::Red];
    token
        .with_ability(Ability::Enchant(ObjectFilter::creature()))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    // "It" is the creature that died, "its controller" its
                    // last one (rule 608.2h).
                    Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Players(PlayerRef::Triggering),
                        amount: Amount::Fixed(1),
                    },
                    Effect::create_tokens(
                        crate::tokens::token(&TREASURE).expect("the Treasure token"),
                        1,
                    ),
                ]),
            )
            .with_text("When enchanted creature dies, it deals 1 damage to its controller and you create a Treasure token."),
        )
}
