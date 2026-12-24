use crate::helpers::*;
use crate::ids::MAGMA_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Magma Phoenix: Flying
// When this creature dies, it deals 3 damage to each creature and each player.
// {3}{R}{R}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMA_PHOENIX,
        "Magma Phoenix",
        "{3}{R}{R}",
        &["Phoenix"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 120.4d: one instruction, all at once.
        Ability::when_dies(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(3),
        })
        .with_text("When this creature dies, it deals 3 damage to each creature and each player."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{3}{R}{R}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{3}{R}{R}: Return this card from your graveyard to your hand.",
    ))
}
