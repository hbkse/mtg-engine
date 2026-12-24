use crate::helpers::*;
use crate::ids::MOONBOW_ILLUSIONIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Moonbow Illusionist: Flying
// {2}, Return a land you control to its owner's hand: Target land becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOONBOW_ILLUSIONIST, "Moonbow Illusionist", "{2}{U}", &["Moonfolk", "Wizard"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![
                mana("{2}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ], vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )], Effect::seq(vec![
                Effect::ChooseBasicLandType,
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ])).with_text("{2}, Return a land you control to its owner's hand: Target land becomes the basic land type of your choice until end of turn."))
}
