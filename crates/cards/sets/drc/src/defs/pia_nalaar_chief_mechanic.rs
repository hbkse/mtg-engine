use crate::helpers::*;
use crate::ids::PIA_NALAAR_CHIEF_MECHANIC;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Pia Nalaar, Chief Mechanic: Whenever one or more artifact creatures you control deal combat damage to a player, you get {E}{E} (two energy counters).
// At the beginning of your end step, you may pay one or more {E}. If you do, create an X/X colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2, where X is the amount of {E} paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_NALAAR_CHIEF_MECHANIC,
        "Pia Nalaar, Chief Mechanic",
        "{G}{U}{R}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        // Once per combat damage step for each player dealt damage (rule
        // 603.2c, "one or more").
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(
                        ObjectFilter::creature()
                            .with(Predicate::Type(vec![CardType::Artifact]))
                            .you_control(),
                    )
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::energy(PlayerRef::Controller, 2),
        )
        .with_text("Whenever one or more artifact creatures you control deal combat damage to a player, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rules 107.14 / 118.12: how much is chosen as it resolves.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::sized_tokens(
                    token("drc", token_ids::NALAAR_AETHERJET),
                    Amount::Fixed(1),
                    Amount::X,
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay one or more {E}. If you do, create an X/X colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2, where X is the amount of {E} paid this way."),
    )
}
