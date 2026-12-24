use crate::helpers::*;
use crate::ids::GETHS_SUMMONS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Geth's Summons: Return up to one target creature card from your graveyard to the battlefield.
// Corrupted — For each opponent who has three or more poison counters as you cast this spell, put up to one target creature card from that player's graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GETHS_SUMMONS, "Geth's Summons", "{2}{B}{B}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent),
            )
            .optional()
            .separate_word()
            .if_cast(corrupted()),
        ],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)),
            Effect::put_onto_battlefield(Objects::Target(1)),
        ]),
    )
}
