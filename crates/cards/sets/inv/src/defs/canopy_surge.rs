use crate::ids::CANOPY_SURGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Canopy Surge: Kicker {2}
// Canopy Surge deals 1 damage to each creature with flying and each player. If this spell was kicked, it deals 4 damage to each creature with flying and each player instead.
pub fn card() -> CardDefinition {
    // Rule 120.4d: one instruction, all at once.
    let surge = |n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Several(vec![
            DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            DamageTo::Players(PlayerRef::EachPlayer),
        ]),
        amount: Amount::Fixed(n),
    };
    CardDefinition::sorcery(CANOPY_SURGE, "Canopy Surge", "{1}{G}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, surge(4), surge(1)),
        )
}
