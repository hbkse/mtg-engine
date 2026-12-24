use crate::helpers::*;
use crate::ids::WIZARD_REPLICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Wizard Replica: Flying
// {U}, Sacrifice this creature: Counter target spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIZARD_REPLICA, "Wizard Replica", "{3}", &["Wizard"], 1, 3)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{U}"), Cost::SacrificeThis], vec![TargetSpec::spell()], Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            }).with_text("{U}, Sacrifice this creature: Counter target spell unless its controller pays {2}."))
}
