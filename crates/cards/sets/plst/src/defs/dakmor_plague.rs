use crate::ids::DAKMOR_PLAGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dakmor Plague: Dakmor Plague deals 3 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAKMOR_PLAGUE, "Dakmor Plague", "{3}{B}{B}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(3),
        },
    )
}
