use crate::ids::ASSIMILATE_THE_WOUNDED;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Assimilate the Wounded: For each opponent, assimilate up to one target creature card from that player's graveyard that was put there from the battlefield this turn. (Put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSIMILATE_THE_WOUNDED, "Assimilate the Wounded", "{2}{B}").spell(
        // "For each opponent": the one opponent, with two players.
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent)
                    .put_into_graveyard_from_battlefield_this_turn(),
            )
            .optional(),
        ],
        // Rule 701.72b.
        Effect::assimilate_card(Objects::Target(0)),
    )
}
