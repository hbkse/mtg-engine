use crate::helpers::*;
use crate::ids::THOUGHTS_OF_RUIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Thoughts of Ruin: Each player sacrifices a land of their choice for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THOUGHTS_OF_RUIN, "Thoughts of Ruin", "{2}{R}{R}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            count: cards_in_your_hand(),
        },
    )
}
