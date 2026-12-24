use crate::ids::CONTINUE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Continue?: Choose up to four target creature cards in your graveyard that were put there from the battlefield this turn. Return them to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTINUE, "Continue?", "{1}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control()
                    .put_into_graveyard_from_battlefield_this_turn(),
            )
            .up_to(Amount::Fixed(4)),
        ],
        Effect::put_onto_battlefield(Objects::EachTarget),
    )
}
