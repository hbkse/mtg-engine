use crate::helpers::*;
use crate::ids::SHIVAN_GORGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Shivan Gorge: {T}: Add {C}.
// {2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIVAN_GORGE, "Shivan Gorge")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent."),
        )
}
