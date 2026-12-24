use crate::ids::CONSULS_SHIELDGUARD;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Consul's Shieldguard: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSULS_SHIELDGUARD,
        "Consul's Shieldguard",
        "{3}{W}",
        &["Dwarf", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Indestructible,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}. If you do, another target attacking creature gains indestructible until end of turn."),
    )
}
