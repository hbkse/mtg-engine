use crate::ids::DISTURBING_PLOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disturbing Plot: Return target creature card from a graveyard to its owner's hand.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTURBING_PLOT, "Disturbing Plot", "{1}{B}")
        .with_ability(Ability::conspire())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
