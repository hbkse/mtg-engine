use crate::ids::BREATH_OF_DARIGAAZ;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Breath of Darigaaz: Kicker {2}
// Breath of Darigaaz deals 1 damage to each creature without flying and each player. If this spell was kicked, it deals 4 damage to each creature without flying and each player instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREATH_OF_DARIGAAZ, "Breath of Darigaaz", "{1}{R}")
        .with_ability(Ability::kicker("{2}"))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::IfElse {
                    condition: Box::new(Condition::Kicked),
                    then: Box::new(Amount::Fixed(4)),
                    otherwise: Box::new(Amount::Fixed(1)),
                },
            },
        )
}
