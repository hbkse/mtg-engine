use crate::helpers::*;
use crate::ids::SORATAMI_SAVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soratami Savant: Flying
// {3}, Return a land you control to its owner's hand: Counter target spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SORATAMI_SAVANT, "Soratami Savant", "{2}{U}{U}", &["Moonfolk", "Wizard"], 2, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![
                mana("{3}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ], vec![TargetSpec::spell()], // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            }).with_text("{3}, Return a land you control to its owner's hand: Counter target spell unless its controller pays {3}."))
}
