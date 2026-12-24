use crate::ids::ARROGANT_POET;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;

// Arrogant Poet: Whenever this creature attacks, you may pay 2 life. If you do, it gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARROGANT_POET,
        "Arrogant Poet",
        "{1}{B}",
        &["Human", "Warlock"],
        2,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::default(),
                life: 2,
            },
            then: Some(Box::new(Effect::gain_keyword(Objects::This, Flying))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may pay 2 life. If you do, it gains flying until end of turn."),
    )
}
