use crate::helpers::*;
use crate::ids::RISEN_EXECUTIONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Risen Executioner: This creature can't block.
// Other Zombie creatures you control get +1/+1.
// You may cast this creature from your graveyard if you pay {1} more to cast it for each other creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISEN_EXECUTIONER,
        "Risen Executioner",
        "{2}{B}{B}",
        &["Zombie", "Warrior"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Zombie").other(),
        1,
        1,
    ))
    // Rule 601.3: it may be cast from the graveyard; 601.2f: {1} more for
    // each other creature card there.
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![]))
    .with_ability(Ability::CostsMoreBy(Amount::IfElse {
        condition: Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard(),
        }),
        then: Box::new(count(creature_card_in_your_graveyard().other())),
        otherwise: Box::new(Amount::Fixed(0)),
    }))
}
