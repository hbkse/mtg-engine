use crate::ids::SOLITUDE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Solitude: Flash
// Lifelink
// When this creature enters, exile up to one other target creature. That creature's controller gains life equal to its power.
// Evoke—Exile a white card from your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLITUDE,
        "Solitude",
        "{3}{W}{W}",
        &["Elemental", "Incarnation"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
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
        .with_text("When this creature enters, exile up to one other target creature. That creature's controller gains life equal to its power."),
    )
    .evoke_with(
        "",
        vec![Cost::ExileMatching(
            ObjectFilter::card_in_hand().you_own().color(Color::White),
        )],
        "Exile a white card from your hand",
    )
}
