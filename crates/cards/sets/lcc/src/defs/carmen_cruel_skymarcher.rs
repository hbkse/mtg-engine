use crate::helpers::*;
use crate::ids::CARMEN_CRUEL_SKYMARCHER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Carmen, Cruel Skymarcher: Flying
// Whenever a player sacrifices a permanent, put a +1/+1 counter on Carmen and you gain 1 life.
// Whenever Carmen attacks, return up to one target permanent card with mana value less than or equal to Carmen's power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARMEN_CRUEL_SKYMARCHER,
        "Carmen, Cruel Skymarcher",
        "{3}{W}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent()),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever a player sacrifices a permanent, put a +1/+1 counter on Carmen and you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_own()
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                )
                .optional(),
            ],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever Carmen attacks, return up to one target permanent card with mana value less than or equal to Carmen's power from your graveyard to the battlefield."),
    )
}
