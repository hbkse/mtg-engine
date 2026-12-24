use crate::helpers::*;
use crate::ids::RESTLESS_SPIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Restless Spire: This land enters tapped.
// {T}: Add {U} or {R}.
// {U}{R}: Until end of turn, this land becomes a 2/1 blue and red Elemental creature with "During your turn, this creature has first strike." It's still a land.
// Whenever this land attacks, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_SPIRE, "Restless Spire")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Blue, ManaType::Red]))
        .with_ability(
            Ability::activated(
                vec![mana("{U}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_colors: Some(vec![Color::Blue, Color::Red]),
                        set_base_pt: Some((2, 1)),
                        add_abilities: vec![Ability::as_long_as(
                            Condition::YourTurn,
                            StaticAbility::GrantAbility {
                                filter: ObjectFilter::attached_self(),
                                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
                            },
                        )],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{U}{R}: Until end of turn, this land becomes a 2/1 blue and red Elemental creature with \"During your turn, this creature has first strike.\" It's still a land."),
        )
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], Effect::scry(1))
                .with_text("Whenever this land attacks, scry 1."),
        )
}
