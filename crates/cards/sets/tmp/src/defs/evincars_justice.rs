use crate::ids::EVINCARS_JUSTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Evincar's Justice: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Evincar's Justice deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EVINCARS_JUSTICE, "Evincar's Justice", "{2}{B}{B}")
        .with_ability(Ability::buyback("{3}"))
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
