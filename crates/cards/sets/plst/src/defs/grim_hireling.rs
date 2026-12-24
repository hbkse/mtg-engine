use crate::helpers::*;
use crate::ids::GRIM_HIRELING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Hireling: Whenever one or more creatures you control deal combat damage to a player, create two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// {B}, Sacrifice X Treasures: Target creature gets -X/-X until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::creature(
        GRIM_HIRELING,
        "Grim Hireling",
        "{3}{B}",
        &["Tiefling", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("afr", token_ids::TREASURE), 2),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create two Treasure tokens."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{B}"),
                Cost::SacrificeX(ObjectFilter::permanent().subtype("Treasure")),
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: minus_x(),
                toughness: minus_x(),
            },
        )
        .with_text("{B}, Sacrifice X Treasures: Target creature gets -X/-X until end of turn. Activate only as a sorcery."),
    )
}
