use crate::helpers::*;
use crate::ids::BLOODFIRE_COLOSSUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bloodfire Colossus: {R}, Sacrifice this creature: It deals 6 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFIRE_COLOSSUS,
        "Bloodfire Colossus",
        "{6}{R}{R}",
        &["Giant"],
        6,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![],
            // The sacrificed creature is the source, as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(6),
            },
        )
        .with_text(
            "{R}, Sacrifice this creature: It deals 6 damage to each creature and each player.",
        ),
    )
}
