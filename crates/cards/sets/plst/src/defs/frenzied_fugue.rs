use crate::ids::FRENZIED_FUGUE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Frenzied Fugue: Enchant permanent
// When this Aura enters and at the beginning of your upkeep, gain control of enchanted permanent until end of turn. Untap that permanent. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FRENZIED_FUGUE,
        "Frenzied Fugue",
        "{3}{R}",
        ObjectFilter::permanent(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Attached,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Attached),
                Effect::gain_keyword(Objects::Attached, Keyword::Haste),
            ]),
        )
        .with_text(
            "When this Aura enters and at the beginning of your upkeep, gain control of enchanted permanent until end of turn. Untap that permanent. It gains haste until end of turn.",
        ),
    )
}
