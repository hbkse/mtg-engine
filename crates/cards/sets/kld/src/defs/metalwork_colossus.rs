use crate::helpers::*;
use crate::ids::METALWORK_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Metalwork Colossus: This spell costs {X} less to cast, where X is the total mana value of noncreature artifacts you control.
// Sacrifice two artifacts: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METALWORK_COLOSSUS,
        "Metalwork Colossus",
        "{11}",
        &["Construct"],
        10,
        10,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .except(ObjectFilter::creature())
                .you_control(),
        ),
        what: Aggregate::TotalManaValue,
    }))
    .with_ability(graveyard_ability(
        vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            2,
            vec![],
        )],
        Effect::ReturnToHand(Objects::This),
        None,
        "Sacrifice two artifacts: Return this card from your graveyard to your hand.",
    ))
}
