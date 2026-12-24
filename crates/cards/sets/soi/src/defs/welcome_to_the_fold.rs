use crate::ids::WELCOME_TO_THE_FOLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Welcome to the Fold: Madness {X}{U}{U} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
// Gain control of target creature if its toughness is 2 or less. If this spell's madness cost was paid, instead gain control of that creature if its toughness is X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WELCOME_TO_THE_FOLD, "Welcome to the Fold", "{2}{U}{U}")
        .with_ability(Ability::madness("{X}{U}{U}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().max_toughness_amount(Amount::IfElse {
                        condition: Box::new(Condition::AlternativeCostPaid(
                            AlternativeCost::Madness,
                        )),
                        then: Box::new(Amount::X),
                        otherwise: Box::new(Amount::Fixed(2)),
                    }),
                },
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            ),
        )
}
