use crate::ids::RUSHED_REBIRTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rushed Rebirth: Choose target creature. When that creature dies this turn, search your library for a creature card with lesser mana value, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSHED_REBIRTH, "Rushed Rebirth", "{B}{G}").spell(
        vec![TargetSpec::creature()],
        // Rule 603.7b: a delayed trigger that lasts this turn; its target 0
        // is the card the creature became, which keeps its mana value.
        Effect::delayed(
            DelayedAt::LeavesBattlefield {
                target: Objects::Target(0),
                to_graveyard: true,
                to_exile: false,
                elsewhere: false,
            },
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        }),
                        -1,
                    )),
                1,
                CardDestination::BattlefieldTapped,
            ),
        )
        .this_turn(),
    )
}
