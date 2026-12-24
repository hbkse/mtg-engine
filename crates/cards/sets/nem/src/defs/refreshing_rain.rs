use crate::helpers::*;
use crate::ids::REFRESHING_RAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Refreshing Rain: If an opponent controls a Swamp and you control a Forest, you may cast this spell without paying its mana cost.
// Target player gains 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFRESHING_RAIN, "Refreshing Rain", "{3}{G}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(Condition::All(vec![
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Swamp")
                        .opponent_controls(),
                ),
                you_control_one(ObjectFilter::permanent().subtype("Forest")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(6),
            },
        )
}
