use crate::helpers::*;
use crate::ids::DOWN_DIRTY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Down // Dirty
// Down ({3}{B}, Sorcery): Target player discards two cards.
// Dirty ({2}{G}, Sorcery): Return target card from your graveyard to your hand.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = DOWN_DIRTY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Down", "{3}{B}").spell(
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        ),
        CardDefinition::sorcery(id, "Dirty", "{2}{G}")
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
