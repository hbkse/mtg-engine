use crate::ids::ASHLINGS_PREROGATIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ashling's Prerogative: As this enchantment enters, choose odd or even. (Zero is even.)
// Each creature with mana value of the chosen quality has haste.
// Each creature without mana value of the chosen quality enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASHLINGS_PREROGATIVE, "Ashling's Prerogative", "{1}{R}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::OddOrEven))
        .with_ability(Ability::grant(
            ObjectFilter::creature().chosen_parity(),
            Keyword::Haste,
        ))
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature().with(!Predicate::Source(SourceRelation::ChosenParity)),
        }))
}
