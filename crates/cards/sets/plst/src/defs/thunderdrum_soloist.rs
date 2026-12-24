use crate::helpers::*;
use crate::ids::THUNDERDRUM_SOLOIST;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Thunderdrum Soloist: Reach
// Opus — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent. If five or more mana was spent to cast that spell, this creature deals 3 damage to each opponent instead.
pub fn card() -> CardDefinition {
    let damage_each_opponent = |n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(PlayerRef::EachOpponent),
        amount: Amount::Fixed(n),
    };
    CardDefinition::creature(THUNDERDRUM_SOLOIST, "Thunderdrum Soloist", "{1}{R}", &["Dwarf", "Bard"], 1, 3)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::if_else(
                    five_or_more_mana_spent(Objects::Triggering),
                    damage_each_opponent(3),
                    damage_each_opponent(1),
                ),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent. If five or more mana was spent to cast that spell, this creature deals 3 damage to each opponent instead."),
        )
}
