use crate::ids::VISIONS_OF_DUPLICITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Visions of Duplicity: Exchange control of two target creatures you don't control.
// Flashback {8}{U}{U}. This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in the command zone. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS_OF_DUPLICITY, "Visions of Duplicity", "{2}{U}")
        .spell(
            vec![
                TargetSpec::creature().opponent_controls(),
                TargetSpec::creature().opponent_controls(),
            ],
            // Rule 701.12b: nothing happens if one player controls both.
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
        // Rules 601.2f / 118.7a.
        .with_ability(Ability::flashback("{8}{U}{U}"))
        .with_ability(Ability::CostsLessBy(Amount::IfElse {
            condition: Box::new(Condition::AlternativeCostPaid(AlternativeCost::Flashback)),
            then: Box::new(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::commander_in_play_or_command_zone(
                    ControllerFilter::You,
                )),
                what: Aggregate::GreatestManaValue,
            }),
            otherwise: Box::new(Amount::Fixed(0)),
        }))
}
