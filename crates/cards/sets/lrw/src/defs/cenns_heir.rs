use crate::helpers::*;
use crate::ids::CENNS_HEIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cenn's Heir: Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Kithkin.
pub fn card() -> CardDefinition {
    let others = || {
        count(
            ObjectFilter::permanent()
                .subtype("Kithkin")
                .attacking()
                .other(),
        )
    };
    CardDefinition::creature(CENNS_HEIR, "Cenn's Heir", "{1}{W}", &["Kithkin", "Soldier"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: others(),
                    toughness: others(),
                },
            )
            .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Kithkin."),
        )
}
