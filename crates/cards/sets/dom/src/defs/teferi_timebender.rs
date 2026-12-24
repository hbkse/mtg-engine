use crate::ids::TEFERI_TIMEBENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi, Timebender: +2: Untap up to one target artifact or creature.
// −3: You gain 2 life and draw two cards.
// −9: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEFERI_TIMEBENDER,
        "Teferi, Timebender",
        "{4}{W}{U}",
        "Teferi",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
                )
                .optional(),
            ],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("+2: Untap up to one target artifact or creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::seq(vec![Effect::gain_life(2), Effect::draw(2)]),
        )
        .with_text("−3: You gain 2 life and draw two cards."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text("−9: Take an extra turn after this one."),
    )
}
