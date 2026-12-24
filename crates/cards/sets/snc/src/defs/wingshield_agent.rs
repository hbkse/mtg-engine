use crate::ids::WINGSHIELD_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wingshield Agent: This creature enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever this creature attacks, up to one other target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGSHIELD_AGENT,
        "Wingshield Agent",
        "{2}{U}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, up to one other target creature gains flying until end of turn."),
    )
}
