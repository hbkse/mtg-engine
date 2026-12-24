use crate::helpers::*;
use crate::ids::JHOIRA_OF_THE_GHITU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Jhoira of the Ghitu: {2}, Exile a nonland card from your hand: Put four time counters on the exiled card. If it doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRA_OF_THE_GHITU,
        "Jhoira of the Ghitu",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_hand()
                        .not_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::ExiledForCost,
                    counter: CounterKind::time(),
                    count: Amount::Fixed(4),
                },
                Effect::gain_suspend(Objects::ExiledForCost),
            ]),
        )
        .with_text("{2}, Exile a nonland card from your hand: Put four time counters on the exiled card. If it doesn't have suspend, it gains suspend."),
    )
}
