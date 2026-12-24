use crate::ids::FUTURE_SIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Future Sight: Play with the top card of your library revealed.
// You may play lands and cast spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FUTURE_SIGHT, "Future Sight", "{2}{U}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
        )))
}
