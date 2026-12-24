use crate::helpers::*;
use crate::ids::JOR_KADEEN_FIRST_GOLDWARDEN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jor Kadeen, First Goldwarden: Trample
// Whenever Jor Kadeen attacks, it gets +X/+X until end of turn, where X is the number of equipped creatures you control. Then if Jor Kadeen's power is 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    let equipped = count(creatures_you_control().equipped(true));
    CardDefinition::creature(
        JOR_KADEEN_FIRST_GOLDWARDEN,
        "Jor Kadeen, First Goldwarden",
        "{R}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::Pump {
                what: Objects::This,
                power: equipped.clone(),
                toughness: equipped,
            },
            Effect::when(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().min_power(4),
                },
                Effect::draw(1),
            ),
        ]))
        .with_text("Whenever Jor Kadeen attacks, it gets +X/+X until end of turn, where X is the number of equipped creatures you control. Then if Jor Kadeen's power is 4 or greater, draw a card."),
    )
}
