use crate::helpers::*;
use crate::ids::SORIN_VENGEFUL_BLOODLORD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Sorin, Vengeful Bloodlord: During your turn, creatures and planeswalkers you control have lifelink.
// +2: Sorin deals 1 damage to target player or planeswalker.
// −X: Return target creature card with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SORIN_VENGEFUL_BLOODLORD,
        "Sorin, Vengeful Bloodlord",
        "{2}{W}{B}",
        "Sorin",
        4,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creature_or_planeswalker().you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::with_filter(TargetFilter::PlayerOrPlaneswalker)],
            Effect::damage(1, 0),
        )
        .with_text("+2: Sorin deals 1 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control()
                    .mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::EntersWith {
                    what: Objects::Target(0),
                    changes: CharacteristicChanges {
                        add_subtypes: strings(&["Vampire"]),
                        ..Default::default()
                    },
                },
                Effect::put_onto_battlefield(Objects::Target(0)),
            ]),
        )
        .with_text("−X: Return target creature card with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition to its other types."),
    )
}
