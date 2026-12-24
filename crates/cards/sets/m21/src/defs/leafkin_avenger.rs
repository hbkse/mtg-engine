use crate::helpers::*;
use crate::ids::LEAFKIN_AVENGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Leafkin Avenger: {T}: Add {G} for each creature with power 4 or greater you control.
// {7}{R}: This creature deals damage equal to its power to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAFKIN_AVENGER,
        "Leafkin Avenger",
        "{2}{R}{G}",
        &["Elemental", "Druid"],
        4,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Green,
            filter: creatures_you_control().min_power(4),
        }),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{7}{R}")],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{7}{R}: This creature deals damage equal to its power to target player or planeswalker."),
    )
}
