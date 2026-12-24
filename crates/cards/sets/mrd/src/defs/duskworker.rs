use crate::helpers::*;
use crate::ids::DUSKWORKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Duskworker: Whenever this creature becomes blocked, regenerate it.
// {3}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSKWORKER, "Duskworker", "{4}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Whenever this creature becomes blocked, regenerate it."),
        )
        .with_ability(
            Ability::activated(vec![mana("{3}")], vec![], Effect::pump_self(1, 0))
                .with_text("{3}: This creature gets +1/+0 until end of turn."),
        )
}
