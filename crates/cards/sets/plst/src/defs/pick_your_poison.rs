use crate::ids::PICK_YOUR_POISON;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pick Your Poison: Choose one —
// • Each opponent sacrifices an artifact of their choice.
// • Each opponent sacrifices an enchantment of their choice.
// • Each opponent sacrifices a creature with flying of their choice.
pub fn card() -> CardDefinition {
    let sacrifice = |filter: ObjectFilter| {
        (
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::sorcery(PICK_YOUR_POISON, "Pick Your Poison", "{G}").modal(vec![
        sacrifice(ObjectFilter::permanent().with_type(CardType::Artifact)),
        sacrifice(ObjectFilter::permanent().with_type(CardType::Enchantment)),
        sacrifice(ObjectFilter::creature().with_keyword(Flying)),
    ])
}
