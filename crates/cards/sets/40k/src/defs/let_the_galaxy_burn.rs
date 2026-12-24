use crate::ids::LET_THE_GALAXY_BURN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Let the Galaxy Burn: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Let the Galaxy Burn deals X plus 2 damage to each creature that didn't enter this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LET_THE_GALAXY_BURN, "Let the Galaxy Burn", "{X}{5}{R}")
        .with_ability(Ability::cascade())
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .with(Predicate::Not(Box::new(Predicate::EnteredZoneThisTurn))),
                ),
                amount: Amount::Plus(Box::new(Amount::X), 2),
            },
        )
}
