use crate::helpers::*;
use crate::ids::SPHINX_OF_THE_REVELATION;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Sphinx of the Revelation: Flying, lifelink
// Whenever you gain life, you get that many {E} (energy counters).
// {W}{U}{U}, {T}, Pay X {E}: Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_REVELATION,
        "Sphinx of the Revelation",
        "{3}{W}{U}",
        &["Sphinx"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::energy(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever you gain life, you get that many {E} (energy counters)."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}{U}{U}"),
                Cost::Tap,
                Cost::PayEnergyAmount(Amount::X),
            ],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
        .with_text("{W}{U}{U}, {T}, Pay X {E}: Draw X cards."),
    )
}
