use crate::helpers::*;
use crate::ids::DIVERSION_UNIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diversion Unit: Flying
// {U}, Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIVERSION_UNIT, "Diversion Unit", "{1}{U}", &["Robot"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                )],
                // Rule 118.12: "unless its controller pays".
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            )
            .with_text("{U}, Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {3}."),
        )
}
