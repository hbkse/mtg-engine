use crate::ids::TOMBSTONE_CAREER_CRIMINAL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tombstone, Career Criminal: When Tombstone enters, return target Villain card from your graveyard to your hand.
// Villain spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMBSTONE_CAREER_CRIMINAL,
        "Tombstone, Career Criminal",
        "{2}{B}",
        &["Human", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Villain"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When Tombstone enters, return target Villain card from your graveyard to your hand.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Villain"),
        amount: 1,
        per: None,
    }))
}
