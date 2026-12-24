use crate::helpers::*;
use crate::ids::BLOODFIRE_DWARF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bloodfire Dwarf: {R}, Sacrifice this creature: It deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODFIRE_DWARF, "Bloodfire Dwarf", "{R}", &["Dwarf"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::SacrificeThis],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "{R}, Sacrifice this creature: It deals 1 damage to each creature without flying.",
            ),
        )
}
