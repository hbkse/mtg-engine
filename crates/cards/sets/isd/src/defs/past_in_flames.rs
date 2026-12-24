use crate::helpers::*;
use crate::ids::PAST_IN_FLAMES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Past in Flames: Each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.
// Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PAST_IN_FLAMES, "Past in Flames", "{3}{R}")
        .with_ability(Ability::flashback("{4}{R}"))
        .spell(
            vec![],
            Effect::GainFlashbackForManaCost {
                what: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
            },
        )
}
