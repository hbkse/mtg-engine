use crate::ids::VULPINE_HARVESTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vulpine Harvester: Whenever one or more Phyrexians you control attack, return target artifact card from your graveyard to the battlefield if its mana value is less than or equal to their total power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULPINE_HARVESTER,
        "Vulpine Harvester",
        "{3}{W}",
        &["Phyrexian", "Fox"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::permanent().subtype("Phyrexian").you_control()),
            ),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Artifact),
            )],
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    // Their power now, or as they last existed (608.2h).
                    filter: ObjectFilter::card_in_graveyard().max_mana_value_amount(
                        Amount::Aggregate {
                            over: Objects::named("them"),
                            what: Aggregate::TotalPowerAsLastExisted,
                        },
                    ),
                },
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        )
        .with_text("Whenever one or more Phyrexians you control attack, return target artifact card from your graveyard to the battlefield if its mana value is less than or equal to their total power."),
    )
}
