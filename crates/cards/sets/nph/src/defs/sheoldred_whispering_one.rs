use crate::helpers::*;
use crate::ids::SHEOLDRED_WHISPERING_ONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Sheoldred, Whispering One: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// At the beginning of your upkeep, return target creature card from your graveyard to the battlefield.
// At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEOLDRED_WHISPERING_ONE,
        "Sheoldred, Whispering One",
        "{5}{B}{B}",
        &["Phyrexian", "Praetor"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("At the beginning of your upkeep, return target creature card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice."),
    )
}
