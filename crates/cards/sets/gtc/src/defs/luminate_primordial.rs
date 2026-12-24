use crate::ids::LUMINATE_PRIMORDIAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Luminate Primordial: Vigilance
// When this creature enters, for each opponent, exile up to one target creature that player controls and that player gains life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMINATE_PRIMORDIAL,
        "Luminate Primordial",
        "{5}{W}{W}",
        &["Avatar"],
        4,
        7,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()).up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Its controller and power as it last existed (608.2h).
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, for each opponent, exile up to one target creature that player controls and that player gains life equal to its power."),
    )
}
