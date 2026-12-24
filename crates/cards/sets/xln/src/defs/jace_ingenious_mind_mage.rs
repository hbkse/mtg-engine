use crate::helpers::*;
use crate::ids::JACE_INGENIOUS_MIND_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jace, Ingenious Mind-Mage: +1: Draw a card.
// +1: Untap all creatures you control.
// −9: Gain control of up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_INGENIOUS_MIND_MAGE,
        "Jace, Ingenious Mind-Mage",
        "{4}{U}{U}",
        "Jace",
        5,
    )
    .legendary()
    .with_ability(Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::Untap(Objects::Matching(creatures_you_control())),
        )
        .with_text("+1: Untap all creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::GainControl {
                what: Objects::EachTarget,
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("−9: Gain control of up to three target creatures."),
    )
}
