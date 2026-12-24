use crate::helpers::*;
use crate::ids::STORM_SKREELIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Storm Skreelix: Flying
// Instant and sorcery spells you cast cost {1} less to cast.
// Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_SKREELIX,
        "Storm Skreelix",
        "{3}{U}{R}",
        &["Drake", "Horror"],
        2,
        4,
    )
    .with_keywords(&[Flying])
    // Rule 601.2f.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell().you_control(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn."),
    )
}
