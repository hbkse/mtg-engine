use crate::ids::VOLCANIC_FALLOUT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Volcanic Fallout: This spell can't be countered.
// Volcanic Fallout deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLCANIC_FALLOUT, "Volcanic Fallout", "{1}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(2),
            },
        )
}
