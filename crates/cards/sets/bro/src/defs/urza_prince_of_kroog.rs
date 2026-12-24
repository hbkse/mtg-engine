use crate::helpers::*;
use crate::ids::URZA_PRINCE_OF_KROOG;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Urza, Prince of Kroog: Artifact creatures you control get +2/+2.
// {6}: Create a token that's a copy of target artifact you control, except it's a 1/1 Soldier creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URZA_PRINCE_OF_KROOG,
        "Urza, Prince of Kroog",
        "{2}{W}{U}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    power_toughness: Some((1, 1)),
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Soldier".to_string()],
                    ..Default::default()
                },
                tapped: false,
},
        )
        .with_text("{6}: Create a token that's a copy of target artifact you control, except it's a 1/1 Soldier creature in addition to its other types."),
    )
}
