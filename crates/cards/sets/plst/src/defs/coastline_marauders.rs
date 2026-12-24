use crate::helpers::*;
use crate::ids::COASTLINE_MARAUDERS;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Coastline Marauders: Trample
// Whenever this creature attacks, it gets +1/+0 until end of turn for each land defending player controls.
// Encore {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COASTLINE_MARAUDERS,
        "Coastline Marauders",
        "{2}{R}",
        &["Human", "Pirate"],
        0,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each land defending player controls."),
    )
    .with_ability(Ability::encore("{4}{R}{R}"))
}
