use crate::ids::LATHNU_HELLION;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Lathnu Hellion: Haste
// When this creature enters, you get {E}{E} (two energy counters).
// At the beginning of your end step, sacrifice this creature unless you pay {E}{E}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATHNU_HELLION,
        "Lathnu Hellion",
        "{2}{R}",
        &["Hellion"],
        4,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(2),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text(
            "At the beginning of your end step, sacrifice this creature unless you pay {E}{E}.",
        ),
    )
}
