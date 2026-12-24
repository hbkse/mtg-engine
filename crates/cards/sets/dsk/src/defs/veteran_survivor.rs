use crate::helpers::*;
use crate::ids::VETERAN_SURVIVOR;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Veteran Survivor: Survival — At the beginning of your second main phase, if this creature is tapped, exile up to one target card from a graveyard.
// As long as there are three or more cards exiled with this creature, it gets +3/+3 and has hexproof. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    let three_exiled = || Condition::AmountAtLeast {
        amount: count(ObjectFilter::card_in_exile().exiled_with_source()),
        n: 3,
    };
    CardDefinition::creature(
        VETERAN_SURVIVOR,
        "Veteran Survivor",
        "{W}",
        &["Human", "Survivor"],
        2,
        1,
    )
    .with_ability(survival(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
        // Rule 607.2a: linked to the "exiled with this creature" ability.
        Effect::ExileWithSource(Objects::Target(0)),
        "Survival — At the beginning of your second main phase, if this creature is tapped, exile up to one target card from a graveyard.",
    ))
    .with_ability(self_static(
        three_exiled(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(self_static(
        three_exiled(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
}
