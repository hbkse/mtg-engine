use crate::helpers::*;
use crate::ids::GLEAM_OF_RESISTANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gleam of Resistance: Creatures you control get +1/+2 until end of turn. Untap those creatures.
// Basic landcycling {1}{W} ({1}{W}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLEAM_OF_RESISTANCE, "Gleam of Resistance", "{4}{W}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(2),
                },
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{1}{W}"))
}
