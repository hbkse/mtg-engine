use crate::helpers::*;
use crate::ids::ROCKCASTER_PLATOON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rockcaster Platoon: {4}{G}: This creature deals 2 damage to each creature with flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCKCASTER_PLATOON,
        "Rockcaster Platoon",
        "{5}{W}{W}",
        &["Rhino", "Soldier"],
        5,
        7,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![],
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "{4}{G}: This creature deals 2 damage to each creature with flying and each player.",
        ),
    )
}
