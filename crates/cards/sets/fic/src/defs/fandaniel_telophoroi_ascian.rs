use crate::helpers::*;
use crate::ids::FANDANIEL_TELOPHOROI_ASCIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Fandaniel, Telophoroi Ascian: Whenever you cast an instant or sorcery spell, surveil 1.
// At the beginning of your end step, each opponent may sacrifice a nontoken creature of their choice. Each opponent who doesn't loses 2 life for each instant and sorcery card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FANDANIEL_TELOPHOROI_ASCIAN, "Fandaniel, Telophoroi Ascian", "{4}{B}", &["Elder", "Wizard"], 4, 5)
    .legendary()
    .with_ability(
        Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::surveil(1))
            .with_text("Whenever you cast an instant or sorcery spell, surveil 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().token(false),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::Scaled(
                            Box::new(count(instant_or_sorcery_in_your_graveyard())),
                            2,
                        ),
                    })),
                }),
            },
        )
        .with_text("At the beginning of your end step, each opponent may sacrifice a nontoken creature of their choice. Each opponent who doesn't loses 2 life for each instant and sorcery card in your graveyard."),
    )
}
