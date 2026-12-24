use crate::ids::HUDDLE_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Huddle Up: Assist (Another player can pay up to {2} of this spell's cost.)
// Two target players each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUDDLE_UP, "Huddle Up", "{2}{U}")
        .with_ability(Ability::assist())
        .spell(
            vec![TargetSpec::player(), TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::EachTargetPlayer,
                count: Amount::Fixed(1),
            },
        )
}
