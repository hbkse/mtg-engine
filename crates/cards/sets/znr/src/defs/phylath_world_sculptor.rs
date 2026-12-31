use crate::helpers::*;
use crate::ids::PHYLATH_WORLD_SCULPTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phylath, World Sculptor: When Phylath enters, create a 0/1 green Plant creature token for each basic land you control.
// Landfall — Whenever a land you control enters, put four +1/+1 counters on target Plant you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYLATH_WORLD_SCULPTOR,
        "Phylath, World Sculptor",
        "{4}{R}{G}",
        &["Elemental"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("znr", token_ids::PLANT_0_1_GREEN),
            count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic)
                    .you_control(),
            ),
        ))
        .with_text("When Phylath enters, create a 0/1 green Plant creature token for each basic land you control."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().subtype("Plant"),
            )],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(4),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, put four +1/+1 counters on target Plant you control."),
    )
}
