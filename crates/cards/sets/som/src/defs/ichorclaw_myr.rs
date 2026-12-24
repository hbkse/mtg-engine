use crate::ids::ICHORCLAW_MYR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ichorclaw Myr: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever this creature becomes blocked, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHORCLAW_MYR,
        "Ichorclaw Myr",
        "{2}",
        &["Phyrexian", "Myr"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever this creature becomes blocked, it gets +2/+2 until end of turn."),
    )
}
