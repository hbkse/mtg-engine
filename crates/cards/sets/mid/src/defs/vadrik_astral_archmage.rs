use crate::helpers::*;
use crate::ids::VADRIK_ASTRAL_ARCHMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vadrik, Astral Archmage: If it's neither day nor night, it becomes day as Vadrik enters.
// Instant and sorcery spells you cast cost {X} less to cast, where X is Vadrik's power.
// Whenever day becomes night or night becomes day, put a +1/+1 counter on Vadrik.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VADRIK_ASTRAL_ARCHMAGE,
        "Vadrik, Astral Archmage",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: instant_or_sorcery_spell(),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::day_night_changes(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever day becomes night or night becomes day, put a +1/+1 counter on Vadrik.",
        ),
    )
}
