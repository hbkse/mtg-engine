use crate::helpers::*;
use crate::ids::GIDEON_BLACKBLADE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon Blackblade: During your turn, Gideon Blackblade is a 4/4 Human Soldier creature with indestructible that's still a planeswalker.
// Prevent all damage that would be dealt to Gideon Blackblade during your turn.
// +1: Up to one other target creature you control gains your choice of vigilance, lifelink, or indestructible until end of turn.
// −6: Exile target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GIDEON_BLACKBLADE,
        "Gideon Blackblade",
        "{1}{W}{W}",
        "Gideon",
        4,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: strings(&["Human", "Soldier"]),
                set_base_pt: Some((4, 4)),
                add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
                ..Default::default()
            },
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
        },
    ))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(creatures_you_control().other()).optional()],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("+1: Up to one other target creature you control gains your choice of vigilance, lifelink, or indestructible until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![TargetSpec::object(nonland_permanent())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−6: Exile target nonland permanent."),
    )
}
