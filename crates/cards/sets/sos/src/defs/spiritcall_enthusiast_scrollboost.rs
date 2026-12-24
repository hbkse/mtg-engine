use crate::ids::SPIRITCALL_ENTHUSIAST_SCROLLBOOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiritcall Enthusiast: Whenever one or more tokens you control enter, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Scrollboost: One or two target creatures each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRITCALL_ENTHUSIAST_SCROLLBOOST,
        "Spiritcall Enthusiast",
        "{2}{W}",
        &["Cat", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).you_control(),
            )),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text(
            "Whenever one or more tokens you control enter, this creature becomes prepared.",
        ),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(SPIRITCALL_ENTHUSIAST_SCROLLBOOST, "Scrollboost", "{1}{W}").spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
