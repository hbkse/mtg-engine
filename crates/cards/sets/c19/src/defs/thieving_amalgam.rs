use crate::helpers::*;
use crate::ids::THIEVING_AMALGAM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Thieving Amalgam: At the beginning of each opponent's upkeep, you manifest the top card of that player's library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever a creature you control but don't own dies, its owner loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THIEVING_AMALGAM, "Thieving Amalgam", "{5}{B}{B}", &["Ape", "Snake"], 6, 7)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            // Rule 701.40a: under your control, whoever owns the card.
            Effect::manifest(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("At the beginning of each opponent's upkeep, you manifest the top card of that player's library."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .except(ObjectFilter::permanent().you_own()),
            ),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::OwnerOf(That::Triggering)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever a creature you control but don't own dies, its owner loses 2 life and you gain 2 life."),
    )
}
