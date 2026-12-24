use crate::ids::SURGE_OF_BRILLIANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Surge of Brilliance: Paradox — Draw a card for each spell you've cast this turn from anywhere other than your hand.
// Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_BRILLIANCE, "Surge of Brilliance", "{1}{U}")
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::spells_cast_this_turn(ObjectFilter::spell().not_cast_from_hand()),
            },
        )
        .with_ability(Ability::foretell("{1}{U}"))
}
