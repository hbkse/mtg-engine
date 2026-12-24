use crate::ids::WELLSPRING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wellspring: Enchant land
// When this Aura enters, gain control of enchanted land until end of turn.
// At the beginning of your upkeep, untap enchanted land. You gain control of that land until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WELLSPRING,
        "Wellspring",
        "{1}{G}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::GainControl {
                what: Objects::Attached,
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
        )
        .with_text("When this Aura enters, gain control of enchanted land until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Attached),
                Effect::GainControl {
                    what: Objects::Attached,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, untap enchanted land. You gain control of that land until end of turn."),
    )
}
